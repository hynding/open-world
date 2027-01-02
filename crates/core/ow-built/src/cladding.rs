//! What fences, walls and hedges look like up close: a picture of upright boards, of plaster
//! and of clipped leaves.
//!
//! The picture has a band for each, one under another. Along a barrier it repeats, and up it a
//! band goes from the foot to [`BAND_HIGH_M`]. It is multiplied into the colour of the barrier.
//! The lowest band is white, for posts, poles, wires and whatever else is plain.

use crate::bridge::{Bar, add_bar};
use crate::mesh::BuiltMesh;
use crate::paint::{LaidPoint, Plan};
use ow_math::{DVec3, SeededRng, hypot};

/// How many pixels the picture is wide and high.
const WIDE_PX: u32 = 256;
const HIGH_PX: u32 = 512;
/// How far the picture reaches along a barrier, and a band up it, in metres. What is higher has
/// the band stretched over it.
const LONG_M: f64 = 2.4;
const BAND_HIGH_M: f64 = 2.0;
/// Where each band is, in pixels from the top.
const BOARDS_PX: (u32, u32) = (0, 160);
const PLASTER_PX: (u32, u32) = (160, 256);
const LEAVES_PX: (u32, u32) = (256, 448);
/// The place of what is plain, as texture coordinates.
const PLAIN_UV: [f32; 2] = [0.5, 0.94];
/// How far inside a band its edges are kept, in pixels, so that none shows the next.
const INSIDE_PX: f64 = 1.5;
/// How wide a board is and the gap beside it, in pixels.
const BOARD_PX: u32 = 16;
const GAP_PX: u32 = 1;
/// The tones of the picture, of 255: of the gaps between boards, of the darkest and the
/// lightest board, of plaster and of leaves.
const GAP: f64 = 70.0;
const BOARD: (f64, f64) = (176.0, 250.0);
const PLASTER: (f64, f64) = (214.0, 250.0);
const LEAF: (f64, f64) = (120.0, 255.0);
const SHADE: f64 = 84.0;
/// How many leaves are drawn, and how long and wide each is, in pixels.
const LEAVES: usize = 2600;
const LEAF_PX: (f64, f64) = (5.0, 2.6);
/// How much lighter the colour of what has each picture is made, since the picture darkens it.
const LIGHTER: [f32; 3] = [1.85, 1.2, 1.9];
/// The seed of the picture: the same draws the same on every machine.
const SEED: u64 = 0xFE9CE;

/// What a barrier is covered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cladding {
    Boards,
    Plaster,
    Leaves,
}

/// The picture of boards, plaster and leaves: four bytes a pixel, row by row from the top, its
/// colours as sRGB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CladdingPicture {
    /// The width, in pixels.
    pub width_px: u32,
    /// The height, in pixels.
    pub height_px: u32,
    /// The pixels.
    pub pixels: Vec<u8>,
}

impl Cladding {
    fn band_px(self) -> (u32, u32) {
        match self {
            Self::Boards => BOARDS_PX,
            Self::Plaster => PLASTER_PX,
            Self::Leaves => LEAVES_PX,
        }
    }

    /// Texture coordinates so many metres along a barrier and up it, whose top is at `high_m`.
    fn uv(self, along_m: f64, up_m: f64, high_m: f64) -> [f32; 2] {
        let (top, foot) = self.band_px();
        let (top, foot) = (f64::from(top) + INSIDE_PX, f64::from(foot) - INSIDE_PX);
        let share = (up_m / high_m.max(BAND_HIGH_M)).clamp(0.0, 1.0);
        [
            (along_m / LONG_M) as f32,
            ((foot + (top - foot) * share) / f64::from(HIGH_PX)) as f32,
        ]
    }

    /// The colour of something covered with it, which looks `color` from afar.
    fn under(self, [r, g, b, a]: [f32; 4]) -> [f32; 4] {
        let [boards, plaster, leaves] = LIGHTER;
        let by = match self {
            Self::Boards => boards,
            Self::Plaster => plaster,
            Self::Leaves => leaves,
        };
        [r * by, g * by, b * by, a]
    }
}

/// Gives every vertex that has no texture coordinates yet those of what is plain.
pub(crate) fn plain_from_here(mesh: &mut BuiltMesh) {
    mesh.uvs.resize(mesh.positions.len(), PLAIN_UV);
}

/// Adds a bar as [`add_bar`] does, covered with something.
pub(crate) fn add_clad_bar(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    along: &[LaidPoint],
    bar: &Bar,
    (color, cladding): ([f32; 4], Cladding),
) {
    plain_from_here(mesh);
    let first = mesh.positions.len();
    add_bar(mesh, world, along, bar, cladding.under(color));
    let uv = |along_m: f64, up_m: f64| cladding.uv(along_m, up_m, bar.high_m);
    let (low_m, high_m) = (bar.low_m.max(0.0), bar.high_m);
    let wide_m = bar.left_m - bar.right_m;
    // Across the top and the ends the picture goes on, for leaves and as good for the others.
    let end = |along_m: f64| {
        [
            uv(along_m, low_m),
            uv(along_m, high_m),
            uv(along_m + wide_m, high_m),
            uv(along_m + wide_m, low_m),
        ]
    };
    let mut uvs = Vec::new();
    if let Some(first) = along.first() {
        uvs.extend(end(first.along_m));
    }
    for pair in along.windows(2) {
        let [from, to] = pair else { continue };
        let (from, to) = (from.along_m, to.along_m);
        let below_m = high_m - wide_m;
        uvs.extend([
            uv(from, low_m),
            uv(to, low_m),
            uv(to, high_m),
            uv(from, high_m),
        ]);
        uvs.extend([
            uv(from, high_m),
            uv(to, high_m),
            uv(to, below_m),
            uv(from, below_m),
        ]);
        uvs.extend([
            uv(from, high_m),
            uv(to, high_m),
            uv(to, low_m),
            uv(from, low_m),
        ]);
        uvs.extend([PLAIN_UV; 4]);
    }
    if let Some(last) = along.last() {
        let [a, b, c, d] = end(last.along_m);
        uvs.extend([d, c, b, a]);
    }
    // A side with no area is left out, and then nobody knows which is which.
    if mesh.positions.len() == first + uvs.len() {
        mesh.uvs.extend(uvs);
    }
    plain_from_here(mesh);
}

/// Draws the picture. It takes a few milliseconds.
pub fn cladding_picture() -> CladdingPicture {
    let mut rng = SeededRng::new(SEED);
    let mut tones = vec![255.0; (WIDE_PX * HIGH_PX) as usize];
    let mut put = |x: u32, y: u32, tone: f64| {
        if let Some(slot) = tones.get_mut((y * WIDE_PX + x) as usize) {
            *slot = tone;
        }
    };
    for board in 0..WIDE_PX / BOARD_PX {
        let own = rng.range(BOARD.0, BOARD.1 - 12.0);
        // Each pixel across a board is a streak of grain down all of it, a little wavy.
        let grain: Vec<f64> = (0..=BOARD_PX).map(|_| rng.range(-12.0, 12.0)).collect();
        let (leans, knot) = (rng.range(0.0, 6.0), rng.range(0.1, 2.5));
        for y in BOARDS_PX.0..BOARDS_PX.1 {
            let down = f64::from(y - BOARDS_PX.0) / f64::from(BOARDS_PX.1 - BOARDS_PX.0);
            let wave = (down * 9.0 + leans).sin() * 0.5 + 0.5;
            for x in 0..BOARD_PX {
                let streak = |at: u32| grain.get(at as usize).copied().unwrap_or(0.0);
                let mut tone = own + streak(x) * (1.0 - wave) + streak(x + 1) * wave;
                let aside = f64::from(x) - f64::from(BOARD_PX) * 0.5;
                if hypot(aside, (down - knot) * 160.0) < 1.8 {
                    tone -= 60.0;
                }
                // The foot is dark with damp.
                tone -= 34.0 * ((down - 0.86) / 0.14).max(0.0);
                if x < GAP_PX {
                    tone = GAP;
                }
                put(board * BOARD_PX + x, y, tone);
            }
        }
    }
    for y in PLASTER_PX.0..PLASTER_PX.1 {
        for x in 0..WIDE_PX {
            put(x, y, rng.range(PLASTER.0, PLASTER.1));
        }
    }
    for y in LEAVES_PX.0..LEAVES_PX.1 {
        for x in 0..WIDE_PX {
            put(x, y, SHADE);
        }
    }
    let high = f64::from(LEAVES_PX.1 - LEAVES_PX.0);
    for leaf in 0..LEAVES {
        let middle = (rng.range(0.0, f64::from(WIDE_PX)), rng.range(0.0, high));
        let (sin, cos) = rng.range(0.0, std::f64::consts::PI).sin_cos();
        // The last ones are over the others, and lie in the light.
        let over = leaf as f64 / LEAVES as f64;
        let tone = LEAF.0 + (LEAF.1 - LEAF.0) * over * rng.range(0.7, 1.0);
        let reach = LEAF_PX.0.ceil() as i64;
        for (dy, dx) in (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (y, x))) {
            let (x, y) = (dx as f64, dy as f64);
            let (along, aside) = (
                (x * cos + y * sin) / LEAF_PX.0,
                (y * cos - x * sin) / LEAF_PX.1,
            );
            if along * along + aside.abs() < 1.0 {
                // It goes over its edges to the other side, both ways.
                let x = (middle.0 as i64 + dx).rem_euclid(i64::from(WIDE_PX)) as u32;
                let y = (middle.1 as i64 + dy).rem_euclid(high as i64) as u32;
                put(x, LEAVES_PX.0 + y, tone * (1.0 + 0.1 * along));
            }
        }
    }
    let pixels = tones
        .iter()
        .flat_map(|tone| {
            let tone = tone.round().clamp(0.0, 255.0) as u8;
            [tone, tone, tone, 255]
        })
        .collect();
    CladdingPicture {
        width_px: WIDE_PX,
        height_px: HIGH_PX,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mean of a band as linear light, 0 to 1.
    fn mean(picture: &CladdingPicture, (from, to): (u32, u32)) -> f32 {
        let row = (picture.width_px * 4) as usize;
        let band = &picture.pixels[from as usize * row..to as usize * row];
        let light = |tone: u8| (f32::from(tone) / 255.0).powf(2.2);
        band.iter().step_by(4).map(|tone| light(*tone)).sum::<f32>() / (band.len() / 4) as f32
    }

    #[test]
    fn a_barrier_keeps_its_colour_from_afar_whatever_covers_it() {
        let picture = cladding_picture();
        assert_eq!(picture.pixels.len(), (WIDE_PX * HIGH_PX * 4) as usize);
        for (cladding, by) in [Cladding::Boards, Cladding::Plaster, Cladding::Leaves]
            .into_iter()
            .zip(LIGHTER)
        {
            let seen = mean(&picture, cladding.band_px()) * by;
            assert!((seen - 1.0).abs() < 0.08, "{cladding:?} {seen}");
        }
        let plain = (PLAIN_UV[1] * HIGH_PX as f32) as u32;
        assert!((mean(&picture, (plain - 20, plain + 20)) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn every_height_is_in_its_own_band() {
        for cladding in [Cladding::Boards, Cladding::Plaster, Cladding::Leaves] {
            let (top, foot) = cladding.band_px();
            for (up_m, high_m) in [(0.0, 1.8), (1.8, 1.8), (-1.0, 1.0), (6.0, 6.0)] {
                let [_, v] = cladding.uv(3.0, up_m, high_m);
                let at_px = v * HIGH_PX as f32;
                assert!(at_px > top as f32 && at_px < foot as f32);
            }
        }
    }
}
