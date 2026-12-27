//! What the crowns of trees look like up close: a picture of leaves with gaps
//! between them, and of the comb of a palm's frond.
//!
//! The left half is leaves, to be repeated up and down and turned round at its
//! sides. The right half is one frond, from its root at the top to its tip.
//! The picture is multiplied into the colour of the leaves, and nothing is
//! drawn where its alpha is low, so that a crown has a ragged edge and light
//! falls through it. The very corner is whole, for trunks and everything that
//! has no leaves.

use ow_math::SeededRng;
use std::f64::consts::TAU;

/// How many pixels the picture is wide and high.
const SIDE_PX: u32 = 256;
/// How wide each half is, in pixels.
const HALF_PX: u32 = SIDE_PX / 2;
/// The place of bare bark and wood in the picture, as texture coordinates.
pub(crate) const SOLID_UV: [f32; 2] = [0.0, 0.0];
/// How far from that place the picture is whole, in pixels.
const SOLID_PX: u32 = 3;
/// How many leaves there are, and how long and wide each is, in pixels.
const LEAVES: usize = 640;
const LEAF_PX: (f64, f64) = (17.0, 7.5);
/// How far apart the leaflets of a frond are along it, how much of that each
/// takes, and how far they reach to each side, in pixels.
const LEAFLET_EVERY_PX: u32 = 12;
const LEAFLET_WIDE_PX: u32 = 8;
const LEAFLET_LONG_PX: u32 = 61;
/// Half the width of the rib down the middle of a frond, in pixels.
const RIB_PX: u32 = 2;
/// The least and the most of the crown's colour a leaf keeps, of 255.
const KEEPS: (f64, f64) = (150.0, 255.0);
/// The seed of the picture: the same draws the same on every machine.
const LEAF_SEED: u64 = 0x1EAF;

/// The picture of leaves: four bytes a pixel, row by row from the top, its
/// colours as sRGB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeafPicture {
    /// The width and the height, in pixels.
    pub side_px: u32,
    /// The pixels.
    pub pixels: Vec<u8>,
}

/// Texture coordinates a share of the way across the leaves and so many times
/// down them.
pub(crate) fn leaf_uv(across: f64, down: f64) -> [f32; 2] {
    [(across * 0.5) as f32, down as f32]
}

/// Texture coordinates on the frond: from one side of it to the other, and
/// from its root to its tip, both 0 to 1.
pub(crate) fn frond_uv(across: f64, along: f64) -> [f32; 2] {
    // Off the very edges, where the picture goes over into the next.
    [
        (0.5 + 0.5 * (0.01 + across * 0.98)) as f32,
        (0.01 + along * 0.98) as f32,
    ]
}

/// Draws the picture.
pub fn leaf_picture() -> LeafPicture {
    let mut rng = SeededRng::new(LEAF_SEED);
    // How much each pixel keeps of the colour; none where there is a gap.
    let mut kept: Vec<Option<u8>> = vec![None; (SIDE_PX * SIDE_PX) as usize];
    let index = |x: u32, y: u32| (y * SIDE_PX + x) as usize;
    let half = (LEAF_PX.0 / 2.0, LEAF_PX.1 / 2.0);
    for _ in 0..LEAVES {
        let middle = (
            rng.range(0.0, f64::from(HALF_PX)),
            rng.range(0.0, f64::from(SIDE_PX)),
        );
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let keeps = rng.range(KEEPS.0 + 30.0, KEEPS.1);
        let reach = half.0.ceil() as i64;
        for (dy, dx) in (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (y, x))) {
            let x = middle.0 as i64 + dx;
            if !(0..i64::from(HALF_PX)).contains(&x) {
                continue;
            }
            let y = (middle.1 as i64 + dy).rem_euclid(i64::from(SIDE_PX));
            let (dx, dy) = (dx as f64, dy as f64);
            let (along, aside) = (dx * cos + dy * sin, dy * cos - dx * sin);
            // A leaf is pointed at both ends.
            let wide = half.1 * (1.0 - (along / half.0).powi(2));
            if aside.abs() < wide {
                // Lighter toward its tip, and dark along its middle.
                let lit = 1.0 + 0.12 * along / half.0 - if aside.abs() < 0.6 { 0.12 } else { 0.0 };
                if let Some(pixel) = kept.get_mut(index(x as u32, y as u32)) {
                    *pixel = Some((keeps * lit).clamp(KEEPS.0, KEEPS.1) as u8);
                }
            }
        }
    }
    for y in 0..SIDE_PX {
        for x in HALF_PX..SIDE_PX {
            let aside = x.abs_diff(HALF_PX + HALF_PX / 2);
            // The leaflets point on toward the tip.
            let at = y + SIDE_PX - aside / 2;
            let is_leaflet = at % LEAFLET_EVERY_PX < LEAFLET_WIDE_PX && aside < LEAFLET_LONG_PX;
            if is_leaflet || aside <= RIB_PX {
                let shade = 40 * ((at / LEAFLET_EVERY_PX) % 2) + aside / 4;
                if let Some(pixel) = kept.get_mut(index(x, y)) {
                    *pixel = Some(255_u32.saturating_sub(shade) as u8);
                }
            }
        }
    }
    // The corner, which all four of the picture's corners meet in.
    let from_corner = |at: u32| at.min(SIDE_PX - 1 - at);
    for y in 0..SIDE_PX {
        for x in 0..SIDE_PX {
            if from_corner(x) < SOLID_PX
                && from_corner(y) < SOLID_PX
                && let Some(pixel) = kept.get_mut(index(x, y))
            {
                *pixel = Some(255);
            }
        }
    }
    let pixels = kept
        .into_iter()
        .flat_map(|kept| match kept {
            Some(keeps) => [keeps, keeps, keeps, 255],
            // A gap has a colour as well, for it is mixed into its edge.
            None => [KEEPS.0 as u8, KEEPS.0 as u8, KEEPS.0 as u8, 0],
        })
        .collect();
    LeafPicture {
        side_px: SIDE_PX,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_cover_most_of_the_picture_and_the_corner_is_whole() {
        let picture = leaf_picture();
        assert_eq!(picture, leaf_picture());
        let side = picture.side_px as usize;
        assert_eq!(picture.pixels.len(), side * side * 4);
        let is_whole = |x: usize, y: usize| picture.pixels[(y * side + x) * 4 + 3] == 255;
        for (from, to) in [(0, side / 2), (side / 2, side)] {
            let whole = (0..side)
                .flat_map(|y| (from..to).map(move |x| (x, y)))
                .filter(|(x, y)| is_whole(*x, *y))
                .count();
            let share = whole as f64 / (side * side / 2) as f64;
            assert!((0.55..0.9).contains(&share), "{share} of a half");
        }
        for (x, y) in [(0, 0), (side - 1, 0), (0, side - 1), (side - 1, side - 1)] {
            assert!(is_whole(x, y));
        }
        assert_eq!(leaf_uv(1.0, 0.0), [0.5, 0.0]);
        assert!(frond_uv(0.0, 0.0)[0] > 0.5 && frond_uv(1.0, 1.0)[0] < 1.0);
    }
}
