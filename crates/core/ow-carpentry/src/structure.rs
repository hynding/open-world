//! Which panels of a structure stand, and whether another fits.

use crate::piece::{CELL_M, Corner, Piece, PieceKind, STEP_M};
use ow_rules::rule_struct;
use std::collections::BTreeMap;

rule_struct! {
    /// Building by hand with panels of lumber.
    pub struct CarpentryRules under "carpentry" {
        /// 1 lets players build; 0 has lumber only be carried.
        enabled: 1.0,
        /// How long there is between one panel and the next, in seconds.
        every_s: 0.3,
        /// How many floors a floor may be from what holds it up.
        reach: 3.0,
        /// The most panels in one structure.
        most_panels: 200.0,
        /// The most structures there are at once.
        most_structures: 16.0,
        /// How near an old structure another panel becomes part of it, in metres.
        joins_within_m: 9.0,
        /// How far panels may be from the first of their structure, in metres.
        spreads_m: 40.0,
        /// How strong a panel is, against one of the same timber in the wall of a house.
        strength: 1.0,
    }
}

/// How far above the ground a corner may be that rests on it: the posts under it reach
/// that far down, in metres.
const POSTS_M: f64 = 0.6;
/// How many corners two panels have in common that hold each other, and how many a panel
/// has on the ground that stands there.
const HOLDS_BY: usize = 2;

/// Why a panel does not go where somebody wants it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unfit {
    /// There is one already.
    Taken,
    /// It would be in the ground.
    Buried,
    /// Nothing would hold it.
    Loose,
    /// There are as many as there may be, or it is too far from the first.
    TooMany,
}

impl Unfit {
    /// What to say about it.
    pub fn text(self) -> &'static str {
        match self {
            Self::Taken => "There is one here already.",
            Self::Buried => "The ground is in the way here.",
            Self::Loose => "Nothing would hold it here.",
            Self::TooMany => "It gets no larger than this.",
        }
    }
}

/// How high a corner of the grid is over the ground, in metres, if the height of the
/// ground there is known. `ground` tells it for metres to the right and ahead.
fn over_ground_m(
    (right, ahead, up): Corner,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> Option<f64> {
    let ground_m = ground(f64::from(right) * CELL_M, f64::from(ahead) * CELL_M)?;
    Some(f64::from(up) * STEP_M - ground_m)
}

/// Whether a panel stands on the ground by itself.
fn is_on_ground(piece: Piece, ground: &dyn Fn(f64, f64) -> Option<f64>) -> bool {
    let corners = piece.corners();
    let on_ground =
        |corner: &&Corner| over_ground_m(**corner, ground).is_some_and(|over_m| over_m < POSTS_M);
    corners.iter().filter(on_ground).count() >= HOLDS_BY
}

/// Which panels stand: those on the ground, and those held by one that does, with no floor
/// further out than `reach` floors. In the order of `pieces`. `ground` tells how high the
/// ground is, in metres on the grid, so many metres to the right and ahead.
pub fn standing(
    pieces: &[Piece],
    ground: &dyn Fn(f64, f64) -> Option<f64>,
    reach: f64,
) -> Vec<bool> {
    let mut by_corner: BTreeMap<Corner, Vec<usize>> = BTreeMap::new();
    for (index, piece) in pieces.iter().enumerate() {
        for corner in piece.corners() {
            by_corner.entry(corner).or_default().push(index);
        }
    }
    // How many floors out each is; the nearest are gone through first.
    let mut out: Vec<Option<u32>> = pieces
        .iter()
        .map(|piece| is_on_ground(*piece, ground).then_some(0))
        .collect();
    let mut open: Vec<usize> = (0..pieces.len()).filter(|i| out[*i].is_some()).collect();
    while !open.is_empty() {
        let mut next = Vec::new();
        for index in open {
            let (Some(piece), Some(Some(far))) = (pieces.get(index), out.get(index).copied())
            else {
                continue;
            };
            let mut shared: BTreeMap<usize, usize> = BTreeMap::new();
            for corner in piece.corners() {
                for other in by_corner.get(&corner).into_iter().flatten() {
                    *shared.entry(*other).or_default() += 1;
                }
            }
            for (other, corners) in shared {
                let is_floor = pieces[other].kind == PieceKind::Floor;
                let its = far + u32::from(is_floor);
                if other != index
                    && corners >= HOLDS_BY
                    && f64::from(its) <= reach
                    && out[other].is_none_or(|now| its < now)
                {
                    out[other] = Some(its);
                    next.push(other);
                }
            }
        }
        open = next;
    }
    out.iter().map(Option::is_some).collect()
}

/// Whether another panel goes into a structure, or why not. `ground` is as in [`standing`].
pub fn fits(
    piece: Piece,
    pieces: &[Piece],
    ground: &dyn Fn(f64, f64) -> Option<f64>,
    rules: &CarpentryRules,
) -> Result<(), Unfit> {
    if pieces.contains(&piece) {
        return Err(Unfit::Taken);
    }
    let far = |square: i8| f64::from(square).abs() * CELL_M;
    if pieces.len() as f64 >= rules.most_panels
        || far(piece.right).max(far(piece.ahead)) > rules.spreads_m
    {
        return Err(Unfit::TooMany);
    }
    // One that is wholly under the ground is of no use to anybody.
    let is_under = |corner: &Corner| {
        over_ground_m(*corner, ground).is_none_or(|over_m| over_m < -PIECE_SHOWS_M)
    };
    if piece.corners().iter().all(is_under) {
        return Err(Unfit::Buried);
    }
    let mut with = pieces.to_vec();
    with.push(piece);
    match standing(&with, ground, rules.reach).last() {
        Some(true) => Ok(()),
        _ => Err(Unfit::Loose),
    }
}

/// How far under the ground a corner may be and still count as seen, in metres.
const PIECE_SHOWS_M: f64 = 0.1;

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(_: f64, _: f64) -> Option<f64> {
        Some(-0.1)
    }

    fn at(kind: PieceKind, right: i8, ahead: i8, up: i8, turn: u8) -> Piece {
        Piece::new(kind, (right, ahead, up), turn)
    }

    #[test]
    fn a_hut_goes_up_and_comes_down_with_its_walls() {
        let rules = CarpentryRules::default();
        let mut hut = Vec::new();
        for piece in [
            at(PieceKind::Floor, 0, 0, 0, 0),
            at(PieceKind::Wall, 0, 0, 0, 0),
            at(PieceKind::Wall, 0, 0, 0, 1),
            at(PieceKind::Wall, 0, 0, 0, 3),
            at(PieceKind::Floor, 0, 0, 2, 0),
        ] {
            assert_eq!(fits(piece, &hut, &flat, &rules), Ok(()), "{piece:?}");
            hut.push(piece);
        }
        assert_eq!(fits(hut[0], &hut, &flat, &rules), Err(Unfit::Taken));
        assert!(
            standing(&hut, &flat, rules.reach)
                .iter()
                .all(|stands| *stands)
        );
        // Without its walls the roof has nothing to lie on.
        let bare = [hut[0], hut[4]];
        assert_eq!(standing(&bare, &flat, rules.reach), [true, false]);
        // One wall holds it.
        let one = [hut[0], hut[4], hut[1]];
        assert_eq!(standing(&one, &flat, rules.reach), [true, true, true]);
    }

    #[test]
    fn a_floor_reaches_only_so_far_out() {
        let rules = CarpentryRules::default();
        let mut pier = vec![at(PieceKind::Wall, 0, 0, 0, 0)];
        for ahead in 1..=3 {
            let floor = at(PieceKind::Floor, 0, ahead, 2, 0);
            assert_eq!(fits(floor, &pier, &flat, &rules), Ok(()));
            pier.push(floor);
        }
        let next = at(PieceKind::Floor, 0, 4, 2, 0);
        assert_eq!(fits(next, &pier, &flat, &rules), Err(Unfit::Loose));
        // A wall under its end carries it further.
        pier.push(at(PieceKind::Wall, 0, 3, 0, 0));
        assert_eq!(fits(next, &pier, &flat, &rules), Ok(()));
    }

    #[test]
    fn ramps_go_on_up_one_after_another() {
        let rules = CarpentryRules::default();
        let first = at(PieceKind::Ramp, 0, 0, 0, 0);
        let second = at(PieceKind::Ramp, 0, 1, 1, 0);
        assert_eq!(fits(first, &[], &flat, &rules), Ok(()));
        assert_eq!(fits(second, &[], &flat, &rules), Err(Unfit::Loose));
        assert_eq!(fits(second, &[first], &flat, &rules), Ok(()));
    }

    #[test]
    fn nothing_goes_into_the_ground_or_on_without_end() {
        let rules = CarpentryRules::default();
        let hill = |_: f64, ahead_m: f64| Some(ahead_m);
        let floor = at(PieceKind::Floor, 0, 2, 0, 0);
        assert_eq!(fits(floor, &[], &hill, &rules), Err(Unfit::Buried));
        let far = at(PieceKind::Floor, 100, 0, 0, 0);
        assert_eq!(fits(far, &[], &flat, &rules), Err(Unfit::TooMany));
        let nowhere = |_: f64, _: f64| None;
        let first = at(PieceKind::Floor, 0, 0, 0, 0);
        assert!(fits(first, &[], &nowhere, &rules).is_err());
        for why in [Unfit::Taken, Unfit::Buried, Unfit::Loose, Unfit::TooMany] {
            assert!(why.text().ends_with('.'));
        }
    }
}
