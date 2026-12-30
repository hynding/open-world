//! What the crowns of trees look like up close: a picture of leaves with gaps
//! between them, and of the comb of a palm's frond.
//!
//! The left half is leaves, to be repeated up and down and turned round at its
//! sides. The quarter beside it is one frond, from its root at the top to its tip.
//! The last quarter is three sprays, one under another: bunches of leaves on twigs
//! with nothing round them, and under them the bough of a conifer, its tip at the top. Beside
//! the place where the first two sprays meet is one round fruit.
//! The picture is multiplied into the colour of the leaves, and nothing is
//! drawn where its alpha is low, so that a crown has a ragged edge and light
//! falls through it. The very corner is whole, for trunks and everything that
//! has no leaves.

use ow_math::SeededRng;
use std::f64::consts::{FRAC_PI_2, TAU};

/// How many pixels the picture is wide and high.
const SIDE_PX: u32 = 1024;
/// How wide the leaves are, and how wide the frond and a spray are, in pixels.
const HALF_PX: u32 = SIDE_PX / 2;
const QUARTER_PX: u32 = SIDE_PX / 4;
/// The place of bare bark and wood in the picture, as texture coordinates.
pub(crate) const SOLID_UV: [f32; 2] = [0.0, 0.0];
/// How far from that place the picture is whole, in pixels.
const SOLID_PX: u32 = 6;
/// How many leaves there are, and how long and wide each is, in pixels.
const LEAVES: usize = 1300;
const LEAF_PX: (f64, f64) = (42.0, 18.5);
/// How many sprays there are, how many leaves each has, how long and wide those are, and how
/// far from its middle they reach, in pixels.
pub(crate) const SPRAYS: usize = 3;
const SPRAY_LEAVES: usize = 230;
const SPRAY_LEAF_PX: (f64, f64) = (32.0, 13.5);
const SPRAY_REACH_PX: f64 = 122.0;
/// How long the picture of a bough is, how many twigs it has and how long the longest is, how
/// long and wide a needle is, and how far it is from one to the next, in pixels.
const BOUGH_PX: f64 = 224.0;
const TWIGS: usize = 19;
const TWIG_PX: f64 = 128.0;
const NEEDLE_PX: (f64, f64) = (26.0, 5.2);
const NEEDLE_EVERY_PX: f64 = 5.6;
/// How much a gap between needles counts as whole, of 255, and how near a needle such a gap is,
/// in pixels. It is less than what is drawn, so that it stays a gap from near; from afar, where
/// many needles and gaps fall on one point of the screen, it keeps the bough from vanishing.
const NEEDLE_GAP_ALPHA: u8 = 88;
const NEEDLE_GAP_PX: u32 = 6;
/// How far apart the leaflets of a frond are along it, how much of that each
/// takes, and how far they reach to each side, in pixels.
const LEAFLET_EVERY_PX: u32 = 24;
const LEAFLET_WIDE_PX: u32 = 16;
const LEAFLET_LONG_PX: u32 = 122;
/// Half the width of the rib down the middle of a frond, in pixels.
const RIB_PX: u32 = 4;
/// The least and the most of the crown's colour a leaf keeps, of 255.
const KEEPS: (f64, f64) = (150.0, 255.0);
/// The seed of the picture: the same draws the same on every machine.
/// Where the middle of the fruit is in the picture and how far it reaches from there, in pixels:
/// in the gap that two round sprays leave between them.
const FRUIT_PX: ((u32, u32), u32) = ((HALF_PX + QUARTER_PX + 30, QUARTER_PX), 28);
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
        (0.5 + 0.25 * (0.01 + across * 0.98)) as f32,
        (0.01 + along * 0.98) as f32,
    ]
}

/// Texture coordinates on one of the [`SPRAYS`], from one side of it to the other and from its
/// top to its foot, both 0 to 1.
pub(crate) fn spray_uv(spray: usize, across: f64, down: f64) -> [f32; 2] {
    spray_uv_of(spray % SPRAYS, across, down)
}

fn spray_uv_of(row: usize, across: f64, down: f64) -> [f32; 2] {
    let within = |share: f64| 0.01 + share * 0.98;
    [
        (0.75 + 0.25 * within(across)) as f32,
        (row as f64 * 0.25 + 0.25 * within(down)) as f32,
    ]
}

/// Texture coordinates on the bough of a conifer: from one side of it to the other, and from
/// its root to its tip, both 0 to 1.
pub(crate) fn bough_uv(across: f64, along: f64) -> [f32; 2] {
    spray_uv_of(SPRAYS, across, 1.0 - along)
}

/// Texture coordinates on the fruit, from one side of it to the other and from its top to its
/// foot, both 0 to 1.
pub(crate) fn fruit_uv(across: f64, down: f64) -> [f32; 2] {
    let ((x, y), reach) = FRUIT_PX;
    [(x, across), (y, down)].map(|(middle, share)| {
        let off = f64::from(reach) * (2.0 * share - 1.0);
        ((f64::from(middle) + off) / f64::from(SIDE_PX)) as f32
    })
}

/// Draws the fruit: a ball that the light falls on from above.
fn draw_fruit(kept: &mut [Option<u8>]) {
    let ((left, top), reach) = FRUIT_PX;
    // The picture is taken from a little beyond the fruit, so that nothing else is on it.
    let radius = f64::from(reach) - 1.0;
    for (y, x) in
        (top - reach..=top + reach).flat_map(|y| (left - reach..=left + reach).map(move |x| (y, x)))
    {
        let off = |at: u32, middle: u32| (f64::from(at) - f64::from(middle)) / radius;
        let (aside, down) = (off(x, left), off(y, top));
        let out = aside * aside + down * down;
        if out <= 1.0
            && let Some(pixel) = kept.get_mut((y * SIDE_PX + x) as usize)
        {
            let lit = 0.45 * (1.0 - out).sqrt() - 0.4 * down + 0.45;
            let keeps = KEEPS.0 + (KEEPS.1 - KEEPS.0) * lit.clamp(0.0, 1.0);
            *pixel = Some(keeps as u8);
        }
    }
}

/// Draws a leaf that is pointed at both ends, `long` by `wide` pixels and turned by `turn_rad`,
/// round a place. `keep` puts a pixel at a place in the picture, and how much it keeps of the
/// colour there.
fn draw_leaf(
    middle: (f64, f64),
    (long, wide): (f64, f64),
    turn_rad: f64,
    keeps: f64,
    mut keep: impl FnMut(i64, i64, u8),
) {
    let half = (long / 2.0, wide / 2.0);
    let (sin, cos) = turn_rad.sin_cos();
    let reach = half.0.ceil() as i64;
    for (dy, dx) in (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (y, x))) {
        let (x, y) = (dx as f64, dy as f64);
        let (along, aside) = (x * cos + y * sin, y * cos - x * sin);
        let wide = half.1 * (1.0 - (along / half.0).powi(2));
        if aside.abs() < wide {
            // Lighter toward its tip, and dark along its middle.
            let lit = 1.0 + 0.12 * along / half.0 - if aside.abs() < 1.0 { 0.12 } else { 0.0 };
            let kept = (keeps * lit).clamp(KEEPS.0, KEEPS.1) as u8;
            keep(middle.0 as i64 + dx, middle.1 as i64 + dy, kept);
        }
    }
}

/// Draws the sprays: leaves that point away from the middle, the outer ones first, so that
/// those over them hide where they are joined on.
fn draw_sprays(rng: &mut SeededRng, kept: &mut [Option<u8>]) {
    for spray in 0..SPRAYS {
        let half = f64::from(QUARTER_PX) * 0.5;
        let middle = (
            f64::from(HALF_PX + QUARTER_PX) + half,
            f64::from(QUARTER_PX) * spray as f64 + half,
        );
        for leaf in 0..SPRAY_LEAVES {
            let inward = leaf as f64 / SPRAY_LEAVES as f64;
            let way = rng.range(0.0, TAU);
            // Longer on some sides than on others.
            let uneven = 0.9 + 0.1 * (way * 3.0 + spray as f64 * 1.7).sin();
            let far = SPRAY_REACH_PX - SPRAY_LEAF_PX.0 * 0.5;
            let out = far * uneven * (1.0 - inward).sqrt() * rng.range(0.9, 1.0);
            let at = (middle.0 + way.cos() * out, middle.1 + way.sin() * out);
            let keeps = rng.range(KEEPS.0 + 25.0, KEEPS.1) - 25.0 * (1.0 - inward);
            let turn = way + rng.range(-0.5, 0.5);
            draw_leaf(at, SPRAY_LEAF_PX, turn, keeps, |x, y, keeps| {
                let place = usize::try_from(y * i64::from(SIDE_PX) + x);
                if let Some(pixel) = place.ok().and_then(|place| kept.get_mut(place)) {
                    *pixel = Some(keeps);
                }
            });
        }
    }
}

/// Draws a conifer's bough: twigs that point on towards its tip, each with needles along it.
fn draw_bough(rng: &mut SeededRng, kept: &mut [Option<u8>]) {
    let left = f64::from(HALF_PX + QUARTER_PX);
    let root = (left + f64::from(QUARTER_PX) * 0.5, f64::from(SIDE_PX) - 8.0);
    let mut needles = |from: (f64, f64), way_rad: f64, long_px: f64, dull: f64| {
        let steps = (long_px / NEEDLE_EVERY_PX) as usize;
        for step in 0..steps {
            let along = (step as f64 + 0.5) * NEEDLE_EVERY_PX;
            let on = (
                from.0 + way_rad.cos() * along,
                from.1 - way_rad.sin() * along,
            );
            for side in [-1.0, 1.0] {
                let way = way_rad + side * rng.range(0.35, 0.75);
                let half = NEEDLE_PX.0 * 0.5;
                let at = (on.0 + way.cos() * half, on.1 - way.sin() * half);
                let keeps = rng.range(KEEPS.0 + 20.0, KEEPS.1) - dull;
                draw_leaf(at, NEEDLE_PX, -way, keeps, |x, y, keeps| {
                    let is_within = (i64::from(HALF_PX + QUARTER_PX) + 1..i64::from(SIDE_PX) - 1)
                        .contains(&x)
                        && y > i64::from(SIDE_PX - QUARTER_PX);
                    let place = usize::try_from(y * i64::from(SIDE_PX) + x);
                    let pixel = place.ok().and_then(|place| kept.get_mut(place));
                    if let Some(pixel) = pixel.filter(|_| is_within) {
                        *pixel = Some(keeps);
                    }
                });
            }
        }
    };
    // From the root up, so that each twig lies over the one behind it.
    for twig in 0..TWIGS {
        let share = twig as f64 / TWIGS as f64;
        let side = if twig % 2 == 0 { 1.0 } else { -1.0 };
        let from = (root.0, root.1 - 12.0 - share * BOUGH_PX * 0.88);
        // Longest a third of the way along.
        let long = TWIG_PX * (1.0 - share).powf(0.75) * (0.55 + share * 1.5).min(1.0);
        needles(from, FRAC_PI_2 + side * 0.8, long, 22.0 * (1.0 - share));
    }
    needles(root, FRAC_PI_2, BOUGH_PX, 0.0);
}

/// Draws the picture.
pub fn leaf_picture() -> LeafPicture {
    let mut rng = SeededRng::new(LEAF_SEED);
    // How much each pixel keeps of the colour; none where there is a gap.
    let mut kept: Vec<Option<u8>> = vec![None; (SIDE_PX * SIDE_PX) as usize];
    let index = |x: u32, y: u32| (y * SIDE_PX + x) as usize;
    for _ in 0..LEAVES {
        let middle = (
            rng.range(0.0, f64::from(HALF_PX)),
            rng.range(0.0, f64::from(SIDE_PX)),
        );
        let turn_rad = rng.range(0.0, TAU);
        let keeps = rng.range(KEEPS.0 + 30.0, KEEPS.1);
        draw_leaf(middle, LEAF_PX, turn_rad, keeps, |x, y, keeps| {
            if !(0..i64::from(HALF_PX)).contains(&x) {
                return;
            }
            let y = y.rem_euclid(i64::from(SIDE_PX));
            if let Some(pixel) = kept.get_mut(index(x as u32, y as u32)) {
                *pixel = Some(keeps);
            }
        });
    }
    draw_sprays(&mut rng, &mut kept);
    draw_bough(&mut rng, &mut kept);
    draw_fruit(&mut kept);
    for y in 0..SIDE_PX {
        for x in HALF_PX..HALF_PX + QUARTER_PX {
            let aside = x.abs_diff(HALF_PX + QUARTER_PX / 2);
            // The leaflets point on toward the tip.
            let at = y + SIDE_PX - aside / 2;
            let is_leaflet = at % LEAFLET_EVERY_PX < LEAFLET_WIDE_PX && aside < LEAFLET_LONG_PX;
            if is_leaflet || aside <= RIB_PX {
                let shade = 40 * ((at / LEAFLET_EVERY_PX) % 2) + aside / 8;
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
    let between_needles = |x: u32, y: u32| {
        let is_bough = x > HALF_PX + QUARTER_PX && y > SIDE_PX - QUARTER_PX;
        let rows = y.saturating_sub(NEEDLE_GAP_PX)..=(y + NEEDLE_GAP_PX).min(SIDE_PX - 1);
        let near = x.saturating_sub(NEEDLE_GAP_PX)..=(x + NEEDLE_GAP_PX).min(SIDE_PX - 1);
        is_bough
            && rows
                .flat_map(|y| near.clone().map(move |x| index(x, y)))
                .any(|at| kept.get(at).is_some_and(Option::is_some))
    };
    let mut pixels = Vec::with_capacity(kept.len() * 4);
    for (y, x) in (0..SIDE_PX).flat_map(|y| (0..SIDE_PX).map(move |x| (y, x))) {
        // A gap has a colour as well, for it is mixed into its edge.
        let gap = KEEPS.0 as u8;
        pixels.extend(match kept.get(index(x, y)).copied().flatten() {
            Some(keeps) => [keeps, keeps, keeps, 255],
            None if between_needles(x, y) => [gap, gap, gap, NEEDLE_GAP_ALPHA],
            None => [gap, gap, gap, 0],
        });
    }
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
        for (from, to) in [(0, side / 2), (side / 2, side * 3 / 4)] {
            let whole = (0..side)
                .flat_map(|y| (from..to).map(move |x| (x, y)))
                .filter(|(x, y)| is_whole(*x, *y))
                .count();
            let share = whole as f64 / (side * (to - from)) as f64;
            assert!((0.55..0.9).contains(&share), "{share} of a half");
        }
        // A spray fills most of a circle in its quarter, and nothing outside it but the fruit.
        let ((fruit_x, fruit_y), reach) = FRUIT_PX;
        let of_fruit = |x: usize, y: usize| {
            let off = x.abs_diff(fruit_x as usize).pow(2) + y.abs_diff(fruit_y as usize).pow(2);
            off < (reach as usize).pow(2)
        };
        for spray in 0..SPRAYS {
            let (left, top, half) = (side * 3 / 4, spray * side / 4, side / 8);
            let (mut leaves, mut circle) = (0, 0);
            for (x, y) in (0..side / 4).flat_map(|y| (0..side / 4).map(move |x| (x, y))) {
                let out = x.abs_diff(half).pow(2) + y.abs_diff(half).pow(2);
                let whole = is_whole(left + x, top + y);
                if out < half * half {
                    circle += 1;
                    leaves += usize::from(whole);
                } else {
                    let is_corner = x + 6 >= side / 4 && (top + y < 6 || top + y + 6 >= side);
                    assert!(
                        !whole || is_corner || of_fruit(left + x, top + y),
                        "{spray} at {x}, {y}"
                    );
                }
            }
            let share = leaves as f64 / circle as f64;
            assert!((0.45..0.9).contains(&share), "{share} of spray {spray}");
        }
        // The fruit is whole and round, and its coordinates take in nothing else.
        let [[west, north], [east, south]] =
            [(0.0, 0.0), (1.0, 1.0)].map(|(x, y)| fruit_uv(x, y).map(|at| at * side as f32));
        for y in north.ceil() as usize..south as usize {
            for x in west.ceil() as usize..east as usize {
                let off = x.abs_diff(fruit_x as usize).pow(2) + y.abs_diff(fruit_y as usize).pow(2);
                if off < (reach as usize - 2).pow(2) {
                    assert!(is_whole(x, y), "no fruit at {x}, {y}");
                } else if off > (reach as usize).pow(2) {
                    assert!(!is_whole(x, y), "more than fruit at {x}, {y}");
                }
            }
        }
        for (x, y) in [(0, 0), (side - 1, 0), (0, side - 1), (side - 1, side - 1)] {
            assert!(is_whole(x, y));
        }
        assert_eq!(leaf_uv(1.0, 0.0), [0.5, 0.0]);
        assert!(frond_uv(0.0, 0.0)[0] > 0.5 && frond_uv(1.0, 1.0)[0] < 0.75);
        assert!(spray_uv(4, 0.0, 0.0)[0] > 0.75 && spray_uv(4, 1.0, 1.0)[1] < 0.5);
        // The bough is under them, wide near its root and narrow at its tip.
        assert!(bough_uv(0.0, 0.0)[1] > 0.99 && bough_uv(0.0, 1.0)[1] > 0.75);
        let wide = |y: usize| (side * 3 / 4..side).filter(|x| is_whole(*x, y)).count();
        let across = |from: usize| (from..from + 24).map(wide).max().unwrap_or(0);
        assert!(across(side - 120) > side / 8, "{}", across(side - 120));
        assert!((1..side / 12).contains(&across(side - side / 4 + 8)));
    }
}
