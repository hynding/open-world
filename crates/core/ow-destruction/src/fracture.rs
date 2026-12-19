//! Coming apart: the pieces a broken thing becomes.

use crate::material::{Failure, Material};
use ow_math::{SeededRng, Vec3};

/// One piece of a broken thing: a box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// Where the piece's middle is from the whole thing's middle, in
    /// metres along the whole's own axes.
    pub centre: Vec3,
    /// The piece's size along the same axes, in metres.
    pub size: Vec3,
}

impl Piece {
    /// The piece's volume in cubic metres.
    pub fn volume_m3(&self) -> f64 {
        f64::from(self.size.x) * f64::from(self.size.y) * f64::from(self.size.z)
    }
}

/// How many pieces a material breaks into when nothing limits it.
fn usual_pieces(material: Material) -> usize {
    match material.failure() {
        Failure::Shatters => 12,
        Failure::Crumbles => 8,
        Failure::Splinters => 4,
        Failure::Cracks => 5,
        Failure::Tears => 2,
        Failure::Bends => 1,
    }
}

/// The nearest a cut comes to the end of a piece, as a share of its
/// length: pieces are uneven but none is a sliver.
const CUT_MARGIN: f64 = 0.3;

fn axis(v: Vec3, axis: usize) -> f32 {
    match axis {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    }
}

fn with_axis(mut v: Vec3, axis: usize, value: f32) -> Vec3 {
    match axis {
        0 => v.x = value,
        1 => v.y = value,
        _ => v.z = value,
    }
    v
}

/// Breaks a box of `size` metres made of `material` into pieces, at most
/// `most` of them. The same `seed` gives the same pieces on every
/// machine, so a server need only send the seed. The pieces fill the box
/// exactly. A material that bends stays in one piece; wood and plants
/// split along their length.
pub fn fracture(size: Vec3, material: Material, seed: u64, most: usize) -> Vec<Piece> {
    let whole = Piece {
        centre: Vec3::ZERO,
        size,
    };
    let wanted = usual_pieces(material).min(most.max(1));
    let mut pieces = vec![whole];
    let mut rng = SeededRng::new(seed);
    let along_only = material.failure() == Failure::Splinters;
    // The axis a thing that splinters is long in: its grain.
    let grain = (0..3).fold(0, |best, a| {
        if axis(size, a) > axis(size, best) {
            a
        } else {
            best
        }
    });
    while pieces.len() < wanted {
        // Split the biggest piece.
        let Some(index) = (0..pieces.len()).max_by(|a, b| {
            pieces[*a]
                .volume_m3()
                .total_cmp(&pieces[*b].volume_m3())
                .then(b.cmp(a))
        }) else {
            break;
        };
        let piece = pieces[index];
        // Wood splits into lengths side by side: cut across one of the
        // short axes. Everything else is cut across its longest axis.
        let cut = if along_only {
            let (a, b) = match grain {
                0 => (1, 2),
                1 => (0, 2),
                _ => (0, 1),
            };
            if axis(piece.size, a) >= axis(piece.size, b) {
                a
            } else {
                b
            }
        } else {
            (0..3).fold(0, |best, a| {
                if axis(piece.size, a) > axis(piece.size, best) {
                    a
                } else {
                    best
                }
            })
        };
        let length = axis(piece.size, cut);
        if length <= 0.0 {
            break;
        }
        let share = rng.range(CUT_MARGIN, 1.0 - CUT_MARGIN) as f32;
        let (first, second) = (length * share, length * (1.0 - share));
        let low = axis(piece.centre, cut) - length * 0.5;
        pieces[index] = Piece {
            centre: with_axis(piece.centre, cut, low + first * 0.5),
            size: with_axis(piece.size, cut, first),
        };
        pieces.push(Piece {
            centre: with_axis(piece.centre, cut, low + first + second * 0.5),
            size: with_axis(piece.size, cut, second),
        });
    }
    pieces
}

/// Cuts a long thing of `size` metres across its length into at most
/// `most` lengths, as a felled trunk or a snapped pole comes apart. The
/// same `seed` gives the same lengths on every machine, and they fill
/// the box exactly.
pub fn lengths(size: Vec3, seed: u64, most: usize) -> Vec<Piece> {
    let long = (0..3).fold(0, |best, a| {
        if axis(size, a) > axis(size, best) {
            a
        } else {
            best
        }
    });
    let whole = axis(size, long);
    let count = most.max(1);
    if whole <= 0.0 {
        return Vec::new();
    }
    // Uneven shares of the length, none under half of an even share.
    let mut rng = SeededRng::new(seed);
    let shares: Vec<f64> = (0..count).map(|_| rng.range(0.5, 1.5)).collect();
    let total: f64 = shares.iter().sum();
    let mut low = -whole * 0.5;
    shares
        .iter()
        .map(|share| {
            let length = whole * (share / total) as f32;
            let piece = Piece {
                centre: with_axis(Vec3::ZERO, long, low + length * 0.5),
                size: with_axis(size, long, length),
            };
            low += length;
            piece
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trunk_comes_apart_in_lengths_that_make_up_the_whole() {
        let trunk = Vec3::new(0.5, 4.0, 0.5);
        let logs = lengths(trunk, 7, 3);
        assert_eq!(logs.len(), 3);
        assert_eq!(logs, lengths(trunk, 7, 3));
        assert_ne!(logs, lengths(trunk, 8, 3));
        let total: f32 = logs.iter().map(|log| log.size.y).sum();
        assert!((total - 4.0).abs() < 1e-4);
        let mut low = -2.0_f32;
        for log in &logs {
            assert!(log.size.x == 0.5 && log.size.z == 0.5 && log.size.y > 0.6);
            assert!((log.centre.y - log.size.y * 0.5 - low).abs() < 1e-4);
            low += log.size.y;
        }
        assert!(lengths(Vec3::ZERO, 1, 3).is_empty());
        assert_eq!(lengths(trunk, 1, 0).len(), 1);
    }

    fn volume(pieces: &[Piece]) -> f64 {
        pieces.iter().map(Piece::volume_m3).sum()
    }

    #[test]
    fn the_pieces_fill_the_whole_and_stay_inside_it() {
        let size = Vec3::new(2.0, 3.0, 0.5);
        for material in Material::ALL {
            let pieces = fracture(size, material, 7, 64);
            assert!((volume(&pieces) - 3.0).abs() < 1e-4, "{material:?}");
            for piece in &pieces {
                for a in 0..3 {
                    let reach = axis(piece.centre, a).abs() + axis(piece.size, a) * 0.5;
                    assert!(
                        reach <= axis(size, a) * 0.5 + 1e-4,
                        "{material:?} {piece:?}"
                    );
                    assert!(axis(piece.size, a) > 0.0);
                }
            }
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_pieces_and_another_seed_others() {
        let size = Vec3::new(1.0, 1.0, 1.0);
        let a = fracture(size, Material::Glass, 42, 64);
        assert_eq!(a, fracture(size, Material::Glass, 42, 64));
        assert_ne!(a, fracture(size, Material::Glass, 43, 64));
        assert_eq!(a.len(), 12);
    }

    #[test]
    fn steel_stays_whole_wood_splits_along_its_length_and_the_cap_holds() {
        let post = Vec3::new(0.2, 4.0, 0.2);
        assert_eq!(fracture(post, Material::Steel, 1, 64).len(), 1);
        let planks = fracture(post, Material::Wood, 1, 64);
        assert_eq!(planks.len(), 4);
        assert!(planks.iter().all(|piece| (piece.size.y - 4.0).abs() < 1e-6));
        assert_eq!(fracture(post, Material::Glass, 1, 3).len(), 3);
        assert_eq!(fracture(post, Material::Glass, 1, 0).len(), 1);
    }
}
