//! What the outside of a building looks like up close: storeys of windows.
//!
//! The map knows a building's outline and height and nothing of its windows,
//! so these are ours. Each of four kinds of front has a small picture of
//! eight bays by eight storeys, all four side by side in one. Its own is
//! repeated over every wall of a building, multiplied into the wall's own
//! colour, and stretched so that a whole number of bays and storeys fits. A
//! second picture of the same size says which panes are lit at night.

use ow_math::SeededRng;

/// How many bays the picture of one kind of front is wide and how many
/// storeys high.
pub const FACADE_CELLS: u32 = 8;
/// How many kinds are side by side in the picture, and how many above one
/// another.
const KINDS_ABREAST: u32 = 2;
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
/// How rough glass is beside a wall, from 0 to 1, and a blind behind glass.
const GLASS_KEEPS: f64 = 0.12;
const BLIND_KEEPS: f64 = 0.3;
/// The colour of a blind, as sRGB.
const BLIND: [u8; 3] = [186, 180, 166];
/// The share of windows with a blind, and with a bar down the middle.
const BLINDS: f64 = 0.35;
const BARS: f64 = 0.5;
/// The share of bays of a front of boards that have no window.
const BLANKS: f64 = 0.45;
/// How high a board is, and how wide and high a brick is, in pixels.
const BOARD_PX: u32 = 4;
const BRICK_PX: (u32, u32) = (8, 4);
/// What the wall's colour is multiplied by where there is brick, and where
/// there is the mortar between, of 255.
const BRICK: [u8; 3] = [214, 142, 116];
const MORTAR: [u8; 3] = [196, 172, 156];
/// The share of windows that are lit at night.
const LIT: f64 = 0.38;
/// The colour of the light in a room, as sRGB.
const ROOM_LIGHT: [f64; 3] = [255.0, 205.0, 138.0];
/// The seed of the picture: any will do, and the same one draws the same
/// picture on every machine.
const FACADE_SEED: u64 = 0xFACA_DE00;

/// A building lower than this, in metres, and on less ground than this, in
/// square metres, is a house.
const HOUSE: (f64, f64) = (8.5, 420.0);
/// A building at least this high, in metres, is a tower.
const TOWER_FROM_M: f64 = 22.0;
/// A lower building on at least this much ground, in square metres, is a hall
/// or a workshop.
const HALL_FROM_M2: f64 = 1_200.0;
/// The shares of houses with walls of boards, of towers with fronts of glass,
/// of halls with fronts of brick, and of all others with each.
const BOARD_HOUSES: f64 = 0.45;
const GLASS_TOWERS: f64 = 0.55;
const BRICK_HALLS: f64 = 0.6;
const BRICK_OTHERS: f64 = 0.26;
const GLASS_OTHERS: f64 = 0.06;

/// How many cells the whole picture is wide and high.
const ALL_CELLS: u32 = FACADE_CELLS * KINDS_ABREAST;

/// The texture coordinates of a point of bare wall in the picture, for
/// everything that has no windows.
pub const BARE_WALL_UV: [f32; 2] = [0.5 / ALL_CELLS as f32, 0.02 / ALL_CELLS as f32];

/// Whether a building so many metres high on so many square metres is a
/// house.
pub(crate) fn is_house(height_m: f64, area_m2: f64) -> bool {
    height_m < HOUSE.0 && area_m2 < HOUSE.1
}

/// What kind of front a building has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Front {
    /// Plain stucco with a window in each bay, as most flats have.
    Stucco,
    /// Boards laid over one another, with a window here and there.
    Boards,
    /// Bands of glass from one end to the other.
    Glass,
    /// Brick, with tall windows of many panes.
    Brick,
}

impl Front {
    const ALL: [Self; (KINDS_ABREAST * KINDS_ABREAST) as usize] =
        [Self::Stucco, Self::Boards, Self::Glass, Self::Brick];

    /// The front of a building so many metres high on so many square metres.
    /// `draw` is a number from 0 to 1 that differs between buildings.
    pub(crate) fn of(height_m: f64, area_m2: f64, draw: f64) -> Self {
        // Another number than the one that says which rooms are lit.
        let draw = (draw * 4_093.0).fract();
        if is_house(height_m, area_m2) {
            if draw < BOARD_HOUSES {
                Self::Boards
            } else {
                Self::Stucco
            }
        } else if height_m >= TOWER_FROM_M {
            if draw < GLASS_TOWERS {
                Self::Glass
            } else {
                Self::Stucco
            }
        } else if area_m2 >= HALL_FROM_M2 && draw < BRICK_HALLS || draw < BRICK_OTHERS {
            Self::Brick
        } else if draw > 1.0 - GLASS_OTHERS {
            Self::Glass
        } else {
            Self::Stucco
        }
    }

    /// Where its picture begins in the whole, in cells.
    fn corner(self) -> (u32, u32) {
        let number = Self::ALL
            .iter()
            .position(|kind| *kind == self)
            .unwrap_or_default() as u32;
        (
            number % KINDS_ABREAST * FACADE_CELLS,
            number / KINDS_ABREAST * FACADE_CELLS,
        )
    }
}

/// The texture coordinates of the corners of a clear pane that is lit at
/// night: left foot, right foot, right top, left top.
pub(crate) fn clear_pane_uv() -> [[f32; 2]; 4] {
    let side = (ALL_CELLS * CELL_PX) as f32;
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
    /// How rough each place is beside the wall, in its green channel and
    /// linear: glass is smooth.
    pub rough: Vec<u8>,
}

/// One window of the picture.
struct Window {
    /// How far down the pane a blind reaches, 0 to 1.
    blind: f64,
    /// Whether there is no window here, where the front leaves some out.
    is_blank: bool,
    bar: bool,
    /// How brightly the room behind it is lit, 0 to 1.
    lit: f64,
}

/// Draws the pictures of walls.
pub fn facade_pictures() -> FacadePictures {
    let mut rng = SeededRng::new(FACADE_SEED);
    let mut windows: Vec<Window> = (0..ALL_CELLS * ALL_CELLS)
        .map(|_| Window {
            is_blank: rng.range(0.0, 1.0) < BLANKS,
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
            is_blank: false,
            bar: false,
            lit: 1.0,
        };
    }
    let side_px = ALL_CELLS * CELL_PX;
    let mut color = Vec::with_capacity((side_px * side_px * 4) as usize);
    let mut light = Vec::with_capacity((side_px * side_px * 4) as usize);
    let mut rough = Vec::with_capacity((side_px * side_px * 4) as usize);
    for y in 0..side_px {
        for x in 0..side_px {
            let (across, down) = (x / CELL_PX, y / CELL_PX);
            let cell = down * ALL_CELLS + across;
            let number = down / FACADE_CELLS * KINDS_ABREAST + across / FACADE_CELLS;
            let front = Front::ALL.get(number as usize).copied();
            let (x, y) = (x % CELL_PX, y % CELL_PX);
            let (own, given, keeps) =
                windows
                    .get(cell as usize)
                    .map_or(matt([255; 3]), |window| match front {
                        Some(Front::Boards) => boards(window, x, y),
                        Some(Front::Glass) => glass(window, x, y),
                        Some(Front::Brick) => brick(window, x, y),
                        _ => pixel(window, x, y),
                    });
            color.extend(own);
            color.push(255);
            light.extend(given);
            light.push(255);
            rough.extend([255, keeps, 0, 255]);
        }
    }
    FacadePictures {
        side_px,
        color,
        light,
        rough,
    }
}

/// One pixel of the pictures: its colour, the light it gives off, and how
/// rough it is beside a wall, of 255.
type Dot = ([u8; 3], [u8; 3], u8);

/// A pixel that is neither glass nor lit.
fn matt(own: [u8; 3]) -> Dot {
    (own, [0; 3], 255)
}

/// What a pane shows a share of the way down it, and the light it gives off.
fn pane(window: &Window, down: f64) -> Dot {
    let covered = down < window.blind;
    let own = if covered {
        BLIND
    } else {
        GLASS.map(|channel| (f64::from(channel) + SKY_IN_GLASS * (1.0 - down)) as u8)
    };
    // A blind lets through some of the light behind it.
    let shines = window.lit * if covered { 0.55 } else { 1.0 };
    let rough = if covered { BLIND_KEEPS } else { GLASS_KEEPS };
    (
        own,
        ROOM_LIGHT.map(|channel| (channel * shines) as u8),
        (255.0 * rough) as u8,
    )
}

/// How far a pixel is from the middle of a bay, and down from the top of a
/// window, if it is within a window `half` pixels to each side and from `top`
/// to `foot`.
fn in_window(x: u32, y: u32, half: u32, (top, foot): (u32, u32)) -> Option<(u32, f64)> {
    let aside = x.abs_diff(CELL_PX / 2);
    ((top..foot).contains(&y) && aside < half)
        .then(|| (aside, f64::from(y - top) / f64::from(foot - top)))
}

/// A pixel of a front of boards: the lines between them, and a small window
/// with a white frame in some bays.
fn boards(window: &Window, x: u32, y: u32) -> Dot {
    if !window.is_blank {
        if let Some((aside, down)) = in_window(x, y, 12, (18, 44)) {
            // A cross in the middle.
            if aside < 1 || (down - 0.5).abs() < 0.03 {
                return matt([255; 3]);
            }
            return pane(window, down);
        }
        if in_window(x, y, 15, (15, 47)).is_some() {
            return matt([255; 3]);
        }
    }
    // The foot of each board stands out and shades the top of the next.
    let keeps = match y % BOARD_PX {
        0 => 196,
        1 => 222,
        _ => 230,
    };
    matt([keeps; 3])
}

/// A pixel of a front of glass: a band of it with bars between the panes, and
/// a dark band under it that hides the floor.
fn glass(window: &Window, x: u32, y: u32) -> Dot {
    if !(6..52).contains(&y) {
        return matt([196; 3]);
    }
    if !(2..CELL_PX - 2).contains(&x) || x.abs_diff(CELL_PX / 2) < 1 || y == 6 || y == 51 {
        return matt([120; 3]);
    }
    pane(window, f64::from(y - 6) / 46.0)
}

/// A pixel of a front of brick: courses of it, and a tall window of many
/// panes with a stone over it.
fn brick(window: &Window, x: u32, y: u32) -> Dot {
    if let Some((aside, down)) = in_window(x, y, 15, (12, 50)) {
        let bar = aside == 0 || aside == 8 || ((down * 4.0).fract() < 0.1 && down > 0.05);
        return if bar {
            matt([70; 3])
        } else {
            pane(window, down)
        };
    }
    if in_window(x, y, 18, (6, 12)).is_some() || in_window(x, y, 18, (50, 53)).is_some() {
        return matt([232, 226, 214]);
    }
    let (across, course) = BRICK_PX;
    let shifted = x + (y / course % 2) * (across / 2);
    let is_joint = y.is_multiple_of(course) || shifted.is_multiple_of(across);
    matt(if is_joint { MORTAR } else { BRICK })
}

/// The colour of one pixel of a bay of stucco, and the light it gives off.
fn pixel(window: &Window, x: u32, y: u32) -> Dot {
    let (left, right) = PANE_ACROSS_PX;
    let (top, foot) = PANE_DOWN_PX;
    let within = |x: u32, y: u32, by: u32| {
        (left - by..right + by).contains(&x) && (top - by..foot + by).contains(&y)
    };
    if within(x, y, 0) {
        let down = f64::from(y - top) / f64::from(foot - top);
        let middle = (left + right) / 2;
        if window.bar && x.abs_diff(middle) < FRAME_PX / 2 + 1 {
            return matt([FRAME_KEEPS; 3]);
        }
        return pane(window, down);
    }
    if within(x, y, FRAME_PX) {
        return matt([FRAME_KEEPS; 3]);
    }
    let sill = foot + FRAME_PX..foot + FRAME_PX + SILL_PX;
    if sill.contains(&y) && (left - SILL_PX..right + SILL_PX).contains(&x) {
        return matt([SILL_KEEPS; 3]);
    }
    matt([255; 3])
}

/// How the picture lies on one wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WallWindows {
    front: Front,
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
    pub(crate) fn on(
        front: Front,
        length_m: f64,
        height_m: f64,
        draw: f64,
        wall: usize,
    ) -> Option<Self> {
        if length_m.is_nan() || length_m < SHORTEST_M || height_m.is_nan() || height_m < LOWEST_M {
            return None;
        }
        let bays = (length_m / BAY_M).round().max(1.0);
        let storeys = (height_m / STOREY_M).round().max(1.0);
        let cells = f64::from(FACADE_CELLS);
        // The wall begins where it is cut the fewest times: anywhere that
        // leaves room for the rest of it before the picture ends.
        let begin = |count: f64, any: f64| any % ((count / cells).ceil() * cells - count + 1.0);
        Some(Self {
            front,
            from: (
                begin(bays, (draw * 1_009.0).floor() + wall as f64 * 3.0),
                begin(storeys, (draw * 7_919.0).floor()),
            ),
            per_m: (bays / length_m, storeys / height_m),
            height_m,
        })
    }

    /// How wide a bay and how high a storey is on a wall, in metres.
    pub(crate) fn cell_m(&self) -> (f64, f64) {
        (1.0 / self.per_m.0, 1.0 / self.per_m.1)
    }

    /// The place in its front's picture, in cells, of a point a distance
    /// along the wall from its left end, seen from outside, and a height
    /// above its foot, in metres. Past eight it goes round to the beginning.
    fn cell(&self, along_m: f64, up_m: f64) -> (f64, f64) {
        (
            self.from.0 + along_m * self.per_m.0,
            self.from.1 + (self.height_m - up_m) * self.per_m.1,
        )
    }

    /// Cuts a piece of the wall, from one distance along it to another and
    /// from one height to another in metres, into pieces that each fit in the
    /// picture once, and gives the texture coordinates of the corners of each:
    /// left foot, right foot, right top, left top.
    pub(crate) fn pieces(&self, (start, end, low, high): Piece) -> Vec<(Piece, [[f32; 2]; 4])> {
        let cells = f64::from(FACADE_CELLS);
        let (first, last) = (self.cell(start, high), self.cell(end, low));
        // Where the picture begins again, in cells, between two places.
        let seams = |from: f64, to: f64| {
            let inner = (1..)
                .map(|turn| ((from / cells).floor() + f64::from(turn)) * cells)
                .take_while(|seam| *seam < to - SEAM_CELLS)
                .filter(|seam| *seam > from + SEAM_CELLS)
                .collect::<Vec<f64>>();
            [vec![from], inner, vec![to]].concat()
        };
        let (across, down) = (seams(first.0, last.0), seams(first.1, last.1));
        let corner = self.front.corner();
        let mut pieces = Vec::new();
        for sides in across.windows(2) {
            for levels in down.windows(2) {
                let ([left, right], [top, foot]) = (sides, levels) else {
                    continue;
                };
                // The turn of the picture the middle of the piece is in.
                let turn = |a: f64, b: f64| (f64::midpoint(a, b) / cells).floor() * cells;
                let (turn_x, turn_y) = (turn(*left, *right), turn(*top, *foot));
                let uv = |x: f64, y: f64| {
                    [
                        ((x - turn_x + f64::from(corner.0)) / f64::from(ALL_CELLS)) as f32,
                        ((y - turn_y + f64::from(corner.1)) / f64::from(ALL_CELLS)) as f32,
                    ]
                };
                let along = |x: f64| (x - self.from.0) / self.per_m.0;
                let up = |y: f64| self.height_m - (y - self.from.1) / self.per_m.1;
                pieces.push((
                    (along(*left), along(*right), up(*foot), up(*top)),
                    [
                        uv(*left, *foot),
                        uv(*right, *foot),
                        uv(*right, *top),
                        uv(*left, *top),
                    ],
                ));
            }
        }
        pieces
    }
}

/// A piece of a wall: where along it the piece starts and ends and the
/// heights of its foot and its top, in metres.
pub(crate) type Piece = (f64, f64, f64, f64);

/// A piece narrower than this is left with its neighbour, in cells.
const SEAM_CELLS: f64 = 0.01;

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
        let rough_at = |uv: [f32; 2]| at(&pictures.rough[1..], uv);
        // Bare wall keeps its colour and gives no light, also next to where
        // it is looked up.
        for step in [-0.002, 0.0, 0.002] {
            let uv = [BARE_WALL_UV[0] + step, BARE_WALL_UV[1]];
            assert_eq!(at(&pictures.color, uv), 255);
            assert_eq!(at(&pictures.light, uv), 0);
            assert_eq!(rough_at(uv), 255);
        }
        // Every window is darker than the wall, and some are lit.
        let cells = FACADE_CELLS as usize;
        let middle = |cell: usize| {
            [
                ((cell % cells) as f32 + 0.4) / ALL_CELLS as f32,
                ((cell / cells) as f32 + 0.65) / ALL_CELLS as f32,
            ]
        };
        let lit = (0..cells * cells)
            .filter(|cell| {
                assert!(at(&pictures.color, middle(*cell)) < 200);
                assert!(rough_at(middle(*cell)) < 100);
                at(&pictures.light, middle(*cell)) > 0
            })
            .count();
        assert!((10..40).contains(&lit), "{lit} windows are lit");
    }

    #[test]
    fn a_whole_number_of_bays_and_storeys_fits_a_wall() {
        let on = |length_m, height_m| WallWindows::on(Front::Glass, length_m, height_m, 0.37, 2);
        let windows = on(20.0, 9.0).unwrap();
        let (start, end) = (windows.cell(0.0, 9.0), windows.cell(20.0, 0.0));
        assert!((end.0 - start.0 - 6.0).abs() < 1e-9, "{start:?} {end:?}");
        assert!((end.1 - start.1 - 3.0).abs() < 1e-9, "{start:?} {end:?}");
        assert!(on(1.0, 9.0).is_none());
        assert!(on(f64::NAN, 9.0).is_none());
    }

    #[test]
    fn a_long_wall_is_cut_so_that_each_piece_stays_in_the_picture_of_its_front() {
        for front in Front::ALL {
            let windows = WallWindows::on(front, 70.0, 60.0, 0.37, 1).unwrap();
            let pieces = windows.pieces((0.0, 70.0, 0.0, 60.0));
            assert_eq!(pieces.len(), 9);
            let area: f64 = pieces
                .iter()
                .map(|((start, end, low, high), _)| (end - start) * (high - low))
                .sum();
            assert!((area - 4_200.0).abs() < 1e-6, "{area}");
            let corner = front.corner();
            let from = [corner.0, corner.1].map(|cell| cell as f32 / ALL_CELLS as f32);
            for uv in pieces.iter().flat_map(|(_, uvs)| uvs) {
                for side in 0..2 {
                    let within = uv[side] - from[side];
                    assert!((-1e-5..=0.5 + 1e-5).contains(&within), "{front:?} {uv:?}");
                }
            }
        }
    }

    #[test]
    fn a_house_is_of_boards_or_stucco_and_towers_are_of_glass_or_stucco() {
        let mut seen = std::collections::BTreeMap::<String, u32>::new();
        let mut boards = 0;
        for step in 0..200 {
            let draw = f64::from(step) / 200.0 + 0.001;
            let house = Front::of(6.0, 150.0, draw);
            assert!(matches!(house, Front::Boards | Front::Stucco));
            boards += u32::from(house == Front::Boards);
            let tower = Front::of(60.0, 900.0, draw);
            assert!(matches!(tower, Front::Glass | Front::Stucco));
            let block = Front::of(12.0, 500.0, draw);
            *seen.entry(format!("{block:?}")).or_default() += 1;
        }
        assert!((60..120).contains(&boards), "{boards}");
        assert_eq!(seen.len(), 3, "{seen:?}");
        assert!(seen["Stucco"] > 80, "{seen:?}");
    }
}
