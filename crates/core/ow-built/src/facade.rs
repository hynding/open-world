//! What the outside of a building looks like up close: storeys of windows.
//!
//! The map knows a building's outline and height and nothing of its windows,
//! so these are ours. One small picture of eight bays by eight storeys is
//! repeated over every wall, multiplied into the wall's own colour, and
//! stretched so that a whole number of bays and storeys fits each wall. A
//! second picture of the same size says which panes are lit at night.

use ow_math::SeededRng;

/// How many bays the picture is wide and how many storeys high.
pub const FACADE_CELLS: u32 = 8;
/// How many pixels each bay is wide and each storey high.
const CELL_PX: u32 = 64;
/// About how wide a bay with one window is, in metres.
const BAY_M: f64 = 3.2;
/// About how high a storey is, in metres.
const STOREY_M: f64 = 3.3;
/// A wall shorter than this has no windows, in metres.
const SHORTEST_M: f64 = 2.0;
/// A wall lower than this has no windows, in metres.
const LOWEST_M: f64 = 2.2;
/// Where a pane begins and ends across its bay, in pixels.
const PANE_ACROSS_PX: (u32, u32) = (17, 47);
/// Where a pane begins and ends down its storey, in pixels.
const PANE_DOWN_PX: (u32, u32) = (14, 45);
/// How thick the frame round a pane is, in pixels.
const FRAME_PX: u32 = 2;
/// How far a sill stands out to each side and how thick it is, in pixels.
const SILL_PX: u32 = 3;
/// How much of the wall's colour its frames, its sills and the shadow under
/// them keep, of 255.
const FRAME_KEEPS: u8 = 150;
const SILL_KEEPS: u8 = 205;
/// The colour of a pane at its foot by day, as sRGB: dark, with some sky.
const GLASS: [u8; 3] = [58, 70, 84];
/// How much brighter a pane is at its top, where it shows more of the sky.
const SKY_IN_GLASS: f64 = 46.0;
/// The colour of a blind, as sRGB.
const BLIND: [u8; 3] = [186, 180, 166];
/// The share of windows with a blind, and with a bar down the middle.
const BLINDS: f64 = 0.35;
const BARS: f64 = 0.5;
/// The share of windows that are lit at night.
const LIT: f64 = 0.38;
/// The colour of the light in a room, as sRGB.
const ROOM_LIGHT: [f64; 3] = [255.0, 205.0, 138.0];
/// The seed of the picture: any will do, and the same one draws the same
/// picture on every machine.
const FACADE_SEED: u64 = 0xFACA_DE00;

/// The texture coordinates of a point of bare wall in the picture, for
/// everything that has no windows.
pub const BARE_WALL_UV: [f32; 2] = [0.5 / FACADE_CELLS as f32, 0.02 / FACADE_CELLS as f32];

/// The texture coordinates of the corners of a clear pane that is lit at
/// night: left foot, right foot, right top, left top.
pub(crate) fn clear_pane_uv() -> [[f32; 2]; 4] {
    let side = (FACADE_CELLS * CELL_PX) as f32;
    let (left, right) = (PANE_ACROSS_PX.0 + 1, PANE_ACROSS_PX.1 - 1);
    let (top, foot) = (PANE_DOWN_PX.0 + 1, PANE_DOWN_PX.1 - 1);
    [(left, foot), (right, foot), (right, top), (left, top)]
        .map(|(x, y)| [x as f32 / side, y as f32 / side])
}

/// The pictures that make up a wall, four bytes a pixel, row by row from the
/// top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacadePictures {
    /// The width and the height of each, in pixels.
    pub side_px: u32,
    /// What the wall's colour is multiplied by, as sRGB.
    pub color: Vec<u8>,
    /// What the windows give off at night, as sRGB; black elsewhere.
    pub light: Vec<u8>,
}

/// One window of the picture.
struct Window {
    /// How far down the pane a blind reaches, 0 to 1.
    blind: f64,
    bar: bool,
    /// How brightly the room behind it is lit, 0 to 1.
    lit: f64,
}

/// Draws the pictures of walls.
pub fn facade_pictures() -> FacadePictures {
    let mut rng = SeededRng::new(FACADE_SEED);
    let mut windows: Vec<Window> = (0..FACADE_CELLS * FACADE_CELLS)
        .map(|_| Window {
            blind: if rng.range(0.0, 1.0) < BLINDS {
                rng.range(0.15, 0.95)
            } else {
                0.0
            },
            bar: rng.range(0.0, 1.0) < BARS,
            lit: if rng.range(0.0, 1.0) < LIT {
                rng.range(0.35, 1.0)
            } else {
                0.0
            },
        })
        .collect();
    // The first is what shop windows are cut from.
    if let Some(first) = windows.first_mut() {
        *first = Window {
            blind: 0.0,
            bar: false,
            lit: 1.0,
        };
    }
    let side_px = FACADE_CELLS * CELL_PX;
    let mut color = Vec::with_capacity((side_px * side_px * 4) as usize);
    let mut light = Vec::with_capacity((side_px * side_px * 4) as usize);
    for y in 0..side_px {
        for x in 0..side_px {
            let cell = (y / CELL_PX) * FACADE_CELLS + x / CELL_PX;
            let (own, given) = windows
                .get(cell as usize)
                .map_or(([255; 3], [0; 3]), |window| {
                    pixel(window, x % CELL_PX, y % CELL_PX)
                });
            color.extend(own);
            color.push(255);
            light.extend(given);
            light.push(255);
        }
    }
    FacadePictures {
        side_px,
        color,
        light,
    }
}

/// The colour of one pixel of a bay, and the light it gives off.
fn pixel(window: &Window, x: u32, y: u32) -> ([u8; 3], [u8; 3]) {
    const NONE: [u8; 3] = [0; 3];
    let (left, right) = PANE_ACROSS_PX;
    let (top, foot) = PANE_DOWN_PX;
    let within = |x: u32, y: u32, by: u32| {
        (left - by..right + by).contains(&x) && (top - by..foot + by).contains(&y)
    };
    if within(x, y, 0) {
        let down = f64::from(y - top) / f64::from(foot - top);
        let middle = (left + right) / 2;
        if window.bar && x.abs_diff(middle) < FRAME_PX / 2 + 1 {
            return ([FRAME_KEEPS; 3], NONE);
        }
        let covered = down < window.blind;
        let own = if covered {
            BLIND
        } else {
            GLASS.map(|channel| (f64::from(channel) + SKY_IN_GLASS * (1.0 - down)) as u8)
        };
        // A blind lets through some of the light behind it.
        let shines = window.lit * if covered { 0.55 } else { 1.0 };
        return (own, ROOM_LIGHT.map(|channel| (channel * shines) as u8));
    }
    if within(x, y, FRAME_PX) {
        return ([FRAME_KEEPS; 3], NONE);
    }
    let sill = foot + FRAME_PX..foot + FRAME_PX + SILL_PX;
    if sill.contains(&y) && (left - SILL_PX..right + SILL_PX).contains(&x) {
        return ([SILL_KEEPS; 3], NONE);
    }
    ([255; 3], NONE)
}

/// How the picture lies on one wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WallWindows {
    /// Where in the picture the wall's top left corner is, in bays and
    /// storeys, and how many of each there are in a metre.
    from: (f64, f64),
    per_m: (f64, f64),
    height_m: f64,
}

impl WallWindows {
    /// The windows of a wall, or `None` for one too small to have any.
    /// `draw` is a number from 0 to 1 that differs between buildings, so
    /// that neighbours do not have the same rooms lit.
    pub(crate) fn on(length_m: f64, height_m: f64, draw: f64, wall: usize) -> Option<Self> {
        if length_m.is_nan() || length_m < SHORTEST_M || height_m.is_nan() || height_m < LOWEST_M {
            return None;
        }
        let bays = (length_m / BAY_M).round().max(1.0);
        let storeys = (height_m / STOREY_M).round().max(1.0);
        let cells = f64::from(FACADE_CELLS);
        Some(Self {
            from: (
                ((draw * 1_009.0).floor() + wall as f64 * 3.0) % cells,
                (draw * 7_919.0).floor() % cells,
            ),
            per_m: (bays / length_m, storeys / height_m),
            height_m,
        })
    }

    /// How wide a bay and how high a storey is on a wall, in metres.
    pub(crate) fn cell_m(&self) -> (f64, f64) {
        (1.0 / self.per_m.0, 1.0 / self.per_m.1)
    }

    /// The texture coordinates of a point a distance along the wall from its
    /// left end, seen from outside, and a height above its foot, in metres.
    pub(crate) fn uv(&self, along_m: f64, up_m: f64) -> [f32; 2] {
        let cells = f64::from(FACADE_CELLS);
        [
            ((self.from.0 + along_m * self.per_m.0) / cells) as f32,
            ((self.from.1 + (self.height_m - up_m) * self.per_m.1) / cells) as f32,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_have_windows_some_of_them_lit_and_bare_wall_between() {
        let pictures = facade_pictures();
        let side = pictures.side_px as usize;
        assert_eq!(pictures.color.len(), side * side * 4);
        assert_eq!(pictures.light.len(), pictures.color.len());
        let at = |picture: &[u8], uv: [f32; 2]| {
            let x = (uv[0] * side as f32) as usize;
            let y = (uv[1] * side as f32) as usize;
            picture[(y * side + x) * 4]
        };
        // Bare wall keeps its colour and gives no light, also next to where
        // it is looked up.
        for step in [-0.002, 0.0, 0.002] {
            let uv = [BARE_WALL_UV[0] + step, BARE_WALL_UV[1]];
            assert_eq!(at(&pictures.color, uv), 255);
            assert_eq!(at(&pictures.light, uv), 0);
        }
        // Every window is darker than the wall, and some are lit.
        let cells = FACADE_CELLS as usize;
        let middle = |cell: usize| {
            [
                ((cell % cells) as f32 + 0.4) / cells as f32,
                ((cell / cells) as f32 + 0.65) / cells as f32,
            ]
        };
        let lit = (0..cells * cells)
            .filter(|cell| {
                assert!(at(&pictures.color, middle(*cell)) < 200);
                at(&pictures.light, middle(*cell)) > 0
            })
            .count();
        assert!((10..40).contains(&lit), "{lit} windows are lit");
    }

    #[test]
    fn a_whole_number_of_bays_and_storeys_fits_a_wall() {
        let windows = WallWindows::on(20.0, 9.0, 0.37, 2).unwrap();
        let (start, end) = (windows.uv(0.0, 9.0), windows.uv(20.0, 0.0));
        let cells = FACADE_CELLS as f32;
        let bays = (end[0] - start[0]) * cells;
        let storeys = (end[1] - start[1]) * cells;
        assert!((bays - 6.0).abs() < 1e-3, "{bays}");
        assert!((storeys - 3.0).abs() < 1e-3, "{storeys}");
        assert!(WallWindows::on(1.0, 9.0, 0.0, 0).is_none());
        assert!(WallWindows::on(f64::NAN, 9.0, 0.0, 0).is_none());
    }
}
