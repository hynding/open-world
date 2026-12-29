//! Which pieces hold which up.
//!
//! Pieces that touch hold each other, and those that reach the ground hold
//! all that hangs together with them. When some are taken away, whatever no
//! longer hangs together with the ground comes down too.

use crate::Piece;
use ow_math::{Quat, Vec3};
use std::collections::BTreeSet;

/// Pieces this near to each other touch, in metres. What touches nothing that
/// way hangs on what is nearest, looked for further and further off.
const TOUCH_M: [f32; 4] = [0.04, 0.15, 0.5, 2.0];
/// A piece that reaches at least this low stands on the ground, in metres.
const GROUND_M: f32 = 0.15;

/// A box in space: what a piece fills, or a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    /// Its middle, in metres.
    pub middle: Vec3,
    /// How it is turned.
    pub rotation: Quat,
    /// Half its size along its own axes, in metres.
    pub half: Vec3,
}

impl Solid {
    /// The box round a piece.
    pub fn of(piece: &Piece) -> Self {
        Self {
            middle: piece.center,
            rotation: piece.rotation,
            half: piece.size * 0.5,
        }
    }

    fn axes(&self) -> [Vec3; 3] {
        [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| self.rotation.rotate(axis))
    }

    /// How far it reaches to each side of its middle along a direction one
    /// metre long, in metres.
    fn reaches_m(&self, along: Vec3) -> f32 {
        let [x, y, z] = self.axes().map(|axis| axis.dot(along).abs());
        x * self.half.x + y * self.half.y + z * self.half.z
    }

    /// Whether another box is no further off than `within_m` metres.
    pub fn is_near(&self, other: &Self, within_m: f32) -> bool {
        let apart = other.middle - self.middle;
        if apart.length() > self.half.length() + other.half.length() + within_m {
            return false;
        }
        let (own, theirs) = (self.axes(), other.axes());
        let crossed = own
            .into_iter()
            .flat_map(|a| theirs.into_iter().map(move |b| a.cross(b)))
            .filter_map(|axis| {
                let long = axis.length();
                (long > 1e-3).then(|| axis * (1.0 / long))
            });
        own.into_iter().chain(theirs).chain(crossed).all(|along| {
            apart.dot(along).abs() <= self.reaches_m(along) + other.reaches_m(along) + within_m
        })
    }

    /// The place in it that is nearest to a point, in metres.
    pub fn nearest(&self, point: Vec3) -> Vec3 {
        let at = self.rotation.inverse().rotate(point - self.middle);
        let kept = Vec3::new(
            at.x.clamp(-self.half.x, self.half.x),
            at.y.clamp(-self.half.y, self.half.y),
            at.z.clamp(-self.half.z, self.half.z),
        );
        self.middle + self.rotation.rotate(kept)
    }
}

/// Which of some pieces hold which.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Holding {
    /// The pieces each one touches.
    touches: Vec<Vec<u32>>,
    /// Those that stand on the ground.
    stands: Vec<bool>,
}

impl Holding {
    /// Works out how pieces hang together that stand on the ground at height
    /// 0. It takes a while for many.
    pub fn new(pieces: &[Piece]) -> Self {
        let solids: Vec<Solid> = pieces.iter().map(Solid::of).collect();
        let half_high = |solid: &Solid| solid.reaches_m(Vec3::Y);
        let mut held = Self {
            touches: vec![Vec::new(); pieces.len()],
            stands: solids
                .iter()
                .map(|solid| solid.middle.y - half_high(solid) <= GROUND_M)
                .collect(),
        };
        // Along X, so that only those side by side are looked at.
        let mut spans: Vec<(f32, f32, usize)> = solids
            .iter()
            .enumerate()
            .map(|(index, solid)| {
                let reach = solid.reaches_m(Vec3::X);
                (solid.middle.x - reach, solid.middle.x + reach, index)
            })
            .collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (round, within_m) in TOUCH_M.into_iter().enumerate() {
            let hangs = held.held(&BTreeSet::new());
            if round > 0 && hangs.iter().all(|it| *it) {
                break;
            }
            for (first, (_, until, a)) in spans.iter().enumerate() {
                let beside = spans[first + 1..]
                    .iter()
                    .take_while(|(from, ..)| *from <= until + within_m);
                for (_, _, b) in beside {
                    // Later on only what still hangs on nothing is joined.
                    let is_open = round == 0 || hangs[*a] != hangs[*b];
                    if is_open && solids[*a].is_near(&solids[*b], within_m) {
                        held.touches[*a].push(*b as u32);
                        held.touches[*b].push(*a as u32);
                    }
                }
            }
        }
        held
    }

    /// Which pieces hang together with the ground when those in `lost` are
    /// gone.
    fn held(&self, lost: &BTreeSet<u32>) -> Vec<bool> {
        let is_left = |index: usize| !lost.contains(&(index as u32));
        let mut held: Vec<bool> = self
            .stands
            .iter()
            .enumerate()
            .map(|(index, stands)| *stands && is_left(index))
            .collect();
        let mut open: Vec<usize> = (0..held.len()).filter(|index| held[*index]).collect();
        while let Some(index) = open.pop() {
            for next in &self.touches[index] {
                let next = *next as usize;
                if !held[next] && is_left(next) {
                    held[next] = true;
                    open.push(next);
                }
            }
        }
        held
    }

    /// The pieces that come down because those in `lost` are gone, in order,
    /// without those. What never hung together with the ground stays.
    pub fn falls(&self, lost: &BTreeSet<u32>) -> Vec<u32> {
        let (before, after) = (self.held(&BTreeSet::new()), self.held(lost));
        (0..before.len() as u32)
            .filter(|index| {
                let at = *index as usize;
                before[at] && !after[at] && !lost.contains(index)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [1.0; 4];

    fn block(at: [f32; 3], size: [f32; 3]) -> Piece {
        Piece::block(Vec3::from_array(at), Vec3::from_array(size), WHITE)
    }

    /// A roof on two posts with a lamp on it, and a letter a little before it.
    fn gate() -> Vec<Piece> {
        vec![
            block([-2.0, 1.5, 0.0], [0.2, 3.0, 0.2]),
            block([2.0, 1.5, 0.0], [0.2, 3.0, 0.2]),
            block([0.0, 3.1, 0.0], [4.4, 0.2, 0.6]),
            block([1.0, 3.3, 0.0], [0.2, 0.2, 0.2]),
            block([0.0, 3.1, -0.4], [0.3, 0.2, 0.05]),
        ]
    }

    fn lost(indices: &[u32]) -> BTreeSet<u32> {
        indices.iter().copied().collect()
    }

    #[test]
    fn a_roof_stays_on_one_post_and_comes_down_without_both() {
        let holding = Holding::new(&gate());
        assert!(holding.falls(&lost(&[])).is_empty());
        assert!(holding.falls(&lost(&[0])).is_empty());
        assert_eq!(holding.falls(&lost(&[0, 1])), [2, 3, 4]);
        // Without the roof what hangs on it comes down, and the posts stay.
        assert_eq!(holding.falls(&lost(&[2])), [3, 4]);
    }

    #[test]
    fn leaning_boxes_touch_only_where_they_do() {
        let beam = Solid::of(&Piece::bar(
            Vec3::ZERO,
            Vec3::new(4.0, 4.0, 0.0),
            0.2,
            WHITE,
        ));
        let at = |x: f32, y: f32| Solid::of(&block([x, y, 0.0], [0.4, 0.4, 0.4]));
        assert!(beam.is_near(&at(2.0, 2.2), 0.0));
        assert!(!beam.is_near(&at(3.0, 1.0), 0.0));
        assert!(beam.is_near(&at(2.6, 1.6), 0.5));
        let near = at(3.0, 1.0).nearest(Vec3::new(9.0, 1.0, 0.0));
        assert!(near.distance(Vec3::new(3.2, 1.0, 0.0)) < 1e-5);
    }
}
