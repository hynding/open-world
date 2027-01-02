//! What the outside of a building looks like up close: storeys of windows.
//!
//! The map knows a building's outline and height and nothing of its windows,
//! so these are ours. Each kind of front has a small picture of eight bays by
//! eight storeys, or by four where only low buildings have it, all of them side
//! by side in one. Its own is
//! repeated over every wall of a building, multiplied into the wall's own
//! colour, and stretched so that a whole number of bays and storeys fits. A
//! second picture of the same size says which panes are lit at night. Under
//! the walls are what roofs are covered with.

use crate::covering::{CELLS_HIGH, Covering};
use crate::style::Style;
use crate::tile::Purpose;
use ow_math::{SeededRng, hypot};
use std::f64::consts::TAU;
use std::sync::OnceLock;

/// How many bays the picture of one kind of front is wide and how many
/// storeys high.
pub const FACADE_CELLS: u32 = 8;
/// How many kinds are side by side in the picture, and how many above one
/// another.
const KINDS_ABREAST: u32 = 2;
/// How many pixels each bay is wide and each storey high.
pub(crate) const CELL_PX: u32 = 128;
/// About how wide a bay with one window is, in metres.
const BAY_M: f64 = 3.2;
/// About how high a storey is, in metres.
const STOREY_M: f64 = 3.3;
/// A wall shorter than this has no windows, in metres.
pub(crate) const SHORTEST_M: f64 = 2.0;
/// A wall lower than this has no windows, in metres.
const LOWEST_M: f64 = 2.2;
/// The shortest wall that has the boards or bricks of its front, in metres: a pier or a corner
/// cut off, too short for a window.
const NARROWEST_M: f64 = 0.2;
/// Where a pane begins and ends across its bay, in pixels.
const PANE_ACROSS_PX: (u32, u32) = (34, 94);
/// Where a pane begins and ends down its storey, in pixels.
const PANE_DOWN_PX: (u32, u32) = (28, 90);
/// How thick the frame round a pane is, in pixels.
const FRAME_PX: u32 = 4;
/// How far a sill stands out to each side and how thick it is, in pixels.
const SILL_PX: u32 = 5;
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
/// The share of windows without a blind that have curtains, how much of the pane they cover on
/// each side, and how wide a fold of them is, in pixels.
const CURTAINS: f64 = 0.4;
const CURTAIN_COVERS: (f64, f64) = (0.12, 0.3);
const FOLD_PX: u32 = 5;
/// How far into the pane the shade of the wall over it and beside it falls, in pixels, and what
/// is left there of the light on it.
const REVEAL_PX: (u32, u32) = (6, 3);
const IN_REVEAL: f64 = 0.45;
/// How much brighter or darker one grain of stucco is than another, how much one part of a wall
/// than another, how much one brick than another and one board, as shares.
const GRAIN: f64 = 0.025;
const PATCHY: f64 = 0.02;
const BRICKS_APART: f64 = 0.16;
const BOARDS_APART: f64 = 0.05;
/// How far under a sill the rain has left it streaked, in pixels, and how dark at most, as a
/// share.
const STREAK_PX: u32 = 26;
const STREAKS: f64 = 0.1;
/// How many pixels are of one patch, across and down.
const PATCH_PX: u32 = 4;
/// Round the place that walls without windows are cut from, the wall is plain this many pixels
/// to each side and down.
const PLAIN_PX: u32 = 8;
/// How high a board is, and how wide and high a brick is, in pixels.
const BOARD_PX: u32 = 8;
const BRICK_PX: (u32, u32) = (8, 4);
/// What the wall's colour is multiplied by where there is brick, and where
/// there is the mortar between, of 255.
const BRICK: [u8; 3] = [214, 142, 116];
const MORTAR: [u8; 3] = [196, 172, 156];
/// Where the pane of a window in hand-laid stucco is, and how far over it an arch reaches, in
/// pixels, and the share of those windows that have one.
const ARCHED_PX: (Px, Px) = ((42, 86), (36, 92));
const ARCH_PX: u32 = 22;
const ARCHES: f64 = 0.45;
/// How much one stroke of the trowel is brighter than the next, as a share.
const TROWELLED: f64 = 0.045;
/// How high a course of shingles on a wall is and how wide a shingle, in pixels.
const COURSE_PX: u32 = 10;
const SHINGLE_PX: u32 = 7;
/// One bay in so many of a wide front has slats and no window, and how wide a slat is, in
/// pixels.
const SLATS_EVERY: usize = 4;
const SLAT_PX: u32 = 8;
/// What the wall's colour is multiplied by where there is wood, of 255.
const WOOD: [u8; 3] = [176, 128, 88];
/// How wide the ribs of a front of the thirties are, in pixels.
const RIBS_PX: u32 = 14;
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
/// One that the map says is a house may be as high and large as this.
const KNOWN_HOUSE: (f64, f64) = (17.0, 2_500.0);
/// One lower than this and on less ground than this is a shed or a garage in a yard.
const SHED: (f64, f64) = (4.6, 30.0);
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
/// The shares of offices with fronts of glass, and of schools with fronts of brick.
const GLASS_OFFICES: f64 = 0.7;
const BRICK_SCHOOLS: f64 = 0.65;

/// How many cells the whole picture is wide, and how many of walls it is high.
pub(crate) const ALL_CELLS: u32 = FACADE_CELLS * KINDS_ABREAST;
/// How many storeys the pictures of fronts that only low buildings have are high.
const LOW_CELLS: u32 = FACADE_CELLS / 2;
/// How many cells the pictures of all fronts are high together.
pub(crate) const WALL_CELLS: u32 = 2 * FACADE_CELLS + 2 * LOW_CELLS;
/// How many cells the whole picture is high, with the roofs under the walls.
const CELLS_DOWN: u32 = BARE_ROW + 1;
/// The row of cells where each front is without windows, for storeys that are in the ground,
/// and how many cells of it each front has.
const BARE_ROW: u32 = WALL_CELLS + Covering::ALL.len() as u32 * CELLS_HIGH;
const BARE_CELLS: u32 = ALL_CELLS / Front::ALL.len() as u32;
/// How much at the edge of a front without windows is left out, in pixels: a board or a brick.
/// Seen from some way off, what is beside it in the picture runs into that: the tiles of roofs
/// were a dashed line across plain walls.
const BARE_EDGE_PX: u32 = 8;
/// How far the ground may reach up a storey before its windows are left out, in metres: a
/// little less than its sills are high.
const TO_SILL_M: f64 = 0.6;

/// The texture coordinates of a point of bare wall in the picture, for
/// everything that has no windows.
pub const BARE_WALL_UV: [f32; 2] = [0.5 / ALL_CELLS as f32, 0.02 / CELLS_DOWN as f32];

/// The texture coordinates of a place in the whole picture, in cells.
pub(crate) fn cell_uv(across: f64, down: f64) -> [f32; 2] {
    [
        (across / f64::from(ALL_CELLS)) as f32,
        (down / f64::from(CELLS_DOWN)) as f32,
    ]
}

/// Whether a building for `purpose`, so many metres high on so many square metres, looks like
/// a house.
pub(crate) fn is_house(purpose: Purpose, height_m: f64, area_m2: f64) -> bool {
    let most = if purpose == Purpose::House {
        KNOWN_HOUSE
    } else {
        HOUSE
    };
    height_m < most.0 && area_m2 < most.1
}

/// Whether a building with no shop in it, its walls so many metres high over the highest ground
/// at it, on so many square metres, is a shed or a garage in somebody's yard. The map says
/// nothing of what most of those are, and calls some houses.
pub(crate) fn is_shed(purpose: Purpose, over_ground_m: f64, area_m2: f64) -> bool {
    let is_home = matches!(purpose, Purpose::Other | Purpose::House);
    is_home && over_ground_m < SHED.0 && area_m2 < SHED.1
}

/// From one pixel to another.
type Px = (u32, u32);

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
    /// Hand-laid stucco, with small windows deep in it, some under an arch.
    Arched,
    /// Shingles of wood, with windows side by side in a broad frame.
    Shingled,
    /// Smooth stucco with wide low windows in thin frames, and a bay of upright slats.
    Wide,
    /// Smooth stucco between upright ribs, with steel windows and a figure under each.
    Deco,
    /// No windows in the picture: what there is, is on the wall.
    Own,
}

impl Front {
    /// All with a picture: those of eight storeys first, and then those of four.
    const ALL: [Self; 8] = [
        Self::Stucco,
        Self::Boards,
        Self::Glass,
        Self::Brick,
        Self::Arched,
        Self::Shingled,
        Self::Wide,
        Self::Deco,
    ];
    /// How many of them have a picture of eight storeys.
    const HIGH: u32 = 4;

    /// The front of a building for `purpose` in a style, so many metres high on so many square
    /// metres. `draw` is a number from 0 to 1 that differs between buildings.
    pub(crate) fn of(
        (purpose, style): (Purpose, Style),
        height_m: f64,
        area_m2: f64,
        draw: f64,
    ) -> Self {
        if purpose.has_own_walls() {
            return Self::Own;
        }
        // Another number than the one that says which rooms are lit.
        let draw = (draw * 4_093.0).fract();
        if let Some(front) = style.look().map(|look| look.front(draw)) {
            return front;
        }
        if purpose == Purpose::Office && height_m >= HOUSE.0 && draw < GLASS_OFFICES {
            Self::Glass
        } else if purpose == Purpose::School && draw < BRICK_SCHOOLS {
            Self::Brick
        } else if is_house(purpose, height_m, area_m2) {
            if draw < BOARD_HOUSES {
                Self::Boards
            } else {
                Self::Stucco
            }
        } else if height_m >= TOWER_FROM_M {
            if draw < GLASS_TOWERS && purpose != Purpose::Flats {
                Self::Glass
            } else {
                Self::Stucco
            }
        } else if area_m2 >= HALL_FROM_M2 && draw < BRICK_HALLS && purpose != Purpose::Flats
            || draw < BRICK_OTHERS
        {
            Self::Brick
        } else if draw > 1.0 - GLASS_OTHERS && purpose != Purpose::Flats {
            Self::Glass
        } else {
            Self::Stucco
        }
    }

    /// A pixel of its picture.
    fn dot(self, window: &Window, at: &Spot) -> Dot {
        match self {
            Self::Boards => boards(window, at),
            Self::Glass => glass(window, at),
            Self::Brick => brick(window, at),
            Self::Arched => arched(window, at),
            Self::Shingled => shingled(window, at),
            Self::Wide => wide(window, at),
            Self::Deco => deco(window, at),
            Self::Stucco | Self::Own => stucco(window, at),
        }
    }

    /// Where the glass is in a bay of its picture, in pixels: from where to where across, and
    /// from where to where down.
    fn glass_px(self) -> &'static [(Px, Px)] {
        match self {
            Self::Stucco => &[(PANE_ACROSS_PX, PANE_DOWN_PX)],
            Self::Boards => &[((40, 88), (36, 88))],
            Self::Glass => &[((4, 62), (14, 102)), ((66, 124), (14, 102))],
            Self::Brick => &[((34, 94), (24, 100))],
            Self::Arched => &[(ARCHED_PX.0, ARCHED_PX.1)],
            Self::Shingled => &[((31, 62), (34, 88)), ((66, 97), (34, 88))],
            Self::Wide => &[((14, 114), (30, 78))],
            Self::Deco => &[((36, 92), (22, 86))],
            Self::Own => &[],
        }
    }

    /// Its number among all.
    fn number(self) -> u32 {
        let number = Self::ALL.iter().position(|kind| *kind == self);
        number.unwrap_or_default() as u32
    }

    /// How many storeys its picture is high.
    fn storeys(self) -> u32 {
        if self.number() < Self::HIGH {
            FACADE_CELLS
        } else {
            LOW_CELLS
        }
    }

    /// Whose picture a cell of the whole is in.
    fn at_cell(across: u32, down: u32) -> Option<Self> {
        let high = Self::HIGH / KINDS_ABREAST * FACADE_CELLS;
        let row = if down < high {
            down / FACADE_CELLS
        } else {
            Self::HIGH / KINDS_ABREAST + (down - high) / LOW_CELLS
        };
        let number = row * KINDS_ABREAST + across / FACADE_CELLS;
        Self::ALL.get(number as usize).copied()
    }

    /// Whether it has no window in a bay of a storey of its picture, in which one was drawn
    /// blank or not.
    fn is_blank(self, bay: usize, is_drawn_blank: bool) -> bool {
        match self {
            Self::Boards | Self::Shingled | Self::Arched => is_drawn_blank,
            Self::Wide => bay % SLATS_EVERY == SLATS_EVERY - 1,
            _ => false,
        }
    }

    /// Where its picture begins in the whole, in cells.
    fn corner(self) -> (u32, u32) {
        let number = self.number();
        let (row, high) = (number / KINDS_ABREAST, Self::HIGH / KINDS_ABREAST);
        (
            number % KINDS_ABREAST * FACADE_CELLS,
            row.min(high) * FACADE_CELLS + row.saturating_sub(high) * LOW_CELLS,
        )
    }
}

/// The texture coordinates of the corners of a clear pane that is lit at
/// night: left foot, right foot, right top, left top.
pub(crate) fn clear_pane_uv() -> [[f32; 2]; 4] {
    let cell = f64::from(CELL_PX);
    let (left, right) = (PANE_ACROSS_PX.0 + 1, PANE_ACROSS_PX.1 - 1);
    let (top, foot) = (PANE_DOWN_PX.0 + 1, PANE_DOWN_PX.1 - 1);
    [(left, foot), (right, foot), (right, top), (left, top)]
        .map(|(x, y)| cell_uv(f64::from(x) / cell, f64::from(y) / cell))
}

/// The pictures that make up a wall, four bytes a pixel, row by row from the
/// top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacadePictures {
    /// The width of each, in pixels.
    pub width_px: u32,
    /// The height of each, in pixels.
    pub height_px: u32,
    /// What the wall's colour is multiplied by, as sRGB.
    pub color: Vec<u8>,
    /// What the windows give off at night, as sRGB; black elsewhere.
    pub light: Vec<u8>,
    /// How rough each place is beside the wall, in its green channel and
    /// linear: glass is smooth. Its red channel says how far out each place stands: 0 is
    /// [`RELIEF_M`] behind 1, and the wall itself is at [`WALL_STANDS`]. Its blue channel says
    /// where a room is seen and how it is lit: see [`CLEAR`].
    pub rough: Vec<u8>,
}

/// What the blue channel of the picture of roughness says of a clear pane with a dark room behind
/// it, of 255. Up to 255 it is the brighter the better the room is lit, and it is 0 where there
/// is no pane, or a blind or a curtain in it.
pub const CLEAR: u8 = 64;
/// How many cells the pictures are wide and high. Each is a bay wide and a storey high.
pub const PICTURE_CELLS: [u32; 2] = [ALL_CELLS, CELLS_DOWN];
/// How far what stands out the most in the pictures is before what is set back the most, in
/// metres.
pub const RELIEF_M: f32 = 0.16;
/// Where the wall itself lies between what is set back the most, 0, and what stands out the
/// most, 1.
pub const WALL_STANDS: f32 = 200.0 / 255.0;
/// The same as it is written in the picture, and how many steps of that a centimetre is.
const FLUSH: u8 = 200;
const STEPS_PER_CM: f64 = 255.0 / (RELIEF_M as f64 * 100.0);
/// How far behind the wall glass is and the frame that holds it, in centimetres: a new window
/// in stucco, one in boards, a front of glass, and one in brick.
const GLASS_IN_CM: [f64; 4] = [10.0, 5.0, 6.0, 12.0];
const FRAME_BEFORE_GLASS_CM: f64 = 2.5;
/// How far sills and the frames of windows in boards stand out, how much the foot of a board
/// stands out over its top, and how far behind bricks the mortar is, in centimetres.
const SILL_OUT_CM: f64 = 3.0;
const TRIM_OUT_CM: f64 = 1.8;
const BOARD_OUT_CM: f64 = 1.4;
const MORTAR_IN_CM: f64 = 0.8;

/// One window of the picture.
#[derive(Clone, Copy)]
struct Window {
    /// How far down the pane a blind reaches, 0 to 1.
    blind: f64,
    /// Whether there is no window here, where the front leaves some out.
    is_blank: bool,
    /// Whether there is no window here, whatever the front.
    is_shut: bool,
    bar: bool,
    /// How brightly the room behind it is lit, 0 to 1.
    lit: f64,
    /// How much of the pane a curtain covers on each side, 0 to 1.
    curtain: f64,
    /// A number from 0 to 1 that tells it from the others.
    own: f64,
    /// Whether it is the first of all, whose bay shop windows and bare walls are cut from.
    is_first: bool,
}

/// A pixel of a cell of the picture.
struct Spot {
    /// How far across the cell it is and how far down, in pixels.
    x: u32,
    y: u32,
    /// How much brighter than the wall it is, as a share: what is from grain to grain, and
    /// what is from patch to patch.
    grain: f64,
    patch: f64,
}

/// The windows of the picture as they are first drawn, row by row from the top.
fn drawn_windows(rng: &mut SeededRng) -> Vec<Window> {
    (0..ALL_CELLS * WALL_CELLS)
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
            curtain: 0.0,
            own: 0.0,
            is_shut: false,
            is_first: false,
        })
        .collect()
}

/// Whether a front has no window in a bay of a storey, both counted from the corner of its
/// picture.
fn is_blank(front: Front, bay: usize, storey: usize) -> bool {
    static BLANK: OnceLock<Vec<bool>> = OnceLock::new();
    let blank = BLANK.get_or_init(|| {
        drawn_windows(&mut SeededRng::new(FACADE_SEED))
            .iter()
            .map(|window| window.is_blank)
            .collect()
    });
    let corner = front.corner();
    let (across, down) = (bay + corner.0 as usize, storey + corner.1 as usize);
    let drawn = blank.get(down * ALL_CELLS as usize + across).copied();
    front.is_blank(bay, drawn.unwrap_or(true))
}

/// Draws the pictures of walls.
pub fn facade_pictures() -> FacadePictures {
    let mut rng = SeededRng::new(FACADE_SEED);
    let mut windows = drawn_windows(&mut rng);
    for window in &mut windows {
        window.own = rng.range(0.0, 1.0);
        if window.blind == 0.0 && rng.range(0.0, 1.0) < CURTAINS {
            window.curtain = rng.range(CURTAIN_COVERS.0, CURTAIN_COVERS.1);
        }
    }
    // The first is what shop windows are cut from.
    if let Some(first) = windows.first_mut() {
        *first = Window {
            blind: 0.0,
            is_blank: false,
            is_shut: false,
            bar: false,
            lit: 1.0,
            curtain: 0.0,
            own: 0.0,
            is_first: true,
        };
    }
    let side_px = ALL_CELLS * CELL_PX;
    let height_px = CELLS_DOWN * CELL_PX;
    let walls_px = WALL_CELLS * CELL_PX;
    let bytes = (side_px * height_px * 4) as usize;
    let mut color = Vec::with_capacity(bytes);
    let mut light = Vec::with_capacity(bytes);
    let mut rough = Vec::with_capacity(bytes);
    let mut patches = Vec::new();
    for y in 0..walls_px {
        if y.is_multiple_of(PATCH_PX) {
            patches = (0..side_px / PATCH_PX)
                .map(|column| patch(column * PATCH_PX, y))
                .collect();
        }
        for x in 0..side_px {
            let (across, down) = (x / CELL_PX, y / CELL_PX);
            let cell = down * ALL_CELLS + across;
            let front = Front::at_cell(across, down).unwrap_or(Front::Stucco);
            let spot = Spot {
                x: x % CELL_PX,
                y: y % CELL_PX,
                grain: rng.range(-GRAIN, GRAIN),
                patch: patches
                    .get((x / PATCH_PX) as usize)
                    .copied()
                    .unwrap_or_default(),
            };
            let dot = windows.get(cell as usize).map_or(matt([255; 3]), |window| {
                let is_blank = front.is_blank((across % FACADE_CELLS) as usize, window.is_blank);
                front.dot(
                    &Window {
                        is_blank,
                        ..*window
                    },
                    &spot,
                )
            });
            dot.add_to([&mut color, &mut light, &mut rough]);
        }
    }
    let high_px = CELLS_HIGH * CELL_PX;
    for (number, y) in (0..height_px - walls_px).map(|y| (y / high_px, y % high_px)) {
        for x in 0..side_px {
            let grain = rng.range(-GRAIN, GRAIN);
            let dot = match Covering::ALL.get(number as usize) {
                Some(covering) => covering.dot(x, y, grain),
                None => without_windows(x, y, grain),
            };
            dot.add_to([&mut color, &mut light, &mut rough]);
        }
    }
    FacadePictures {
        width_px: side_px,
        height_px,
        color,
        light,
        rough,
    }
}

/// The pixel so far across and down the row of fronts without windows, `grain` brighter.
fn without_windows(x: u32, y: u32, grain: f64) -> Dot {
    let cell = x / CELL_PX;
    let front = Front::ALL.get((cell / BARE_CELLS) as usize).copied();
    let window = Window {
        blind: 0.0,
        is_blank: true,
        is_shut: true,
        bar: false,
        lit: 0.0,
        curtain: 0.0,
        own: 0.0,
        is_first: false,
    };
    let spot = Spot {
        x: x % CELL_PX,
        y,
        grain,
        patch: 0.0,
    };
    front.unwrap_or(Front::Stucco).dot(&window, &spot)
}

/// One pixel of the pictures.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dot {
    /// Its colour and the light it gives off, as sRGB.
    own: [u8; 3],
    given: [u8; 3],
    /// How rough it is beside a wall, of 255.
    keeps: u8,
    /// How far out it stands, of 255: a wall does at [`FLUSH`].
    stands: u8,
    /// What is seen of the room behind it, of 255: 0 for what nobody looks through, and from
    /// [`CLEAR`] on how brightly that room is lit at night.
    clear: u8,
}

impl Dot {
    /// What is between this and another one, a share of the way there, 0 to 1.
    fn toward(self, to: Self, share: f64) -> Self {
        let mix = |from: u8, to: u8| {
            (f64::from(from) + (f64::from(to) - f64::from(from)) * share).round() as u8
        };
        let mix_all = |from: [u8; 3], to: [u8; 3]| {
            let [a, b, c] = from;
            let [d, e, f] = to;
            [mix(a, d), mix(b, e), mix(c, f)]
        };
        Self {
            own: mix_all(self.own, to.own),
            given: mix_all(self.given, to.given),
            keeps: mix(self.keeps, to.keeps),
            stands: mix(self.stands, to.stands),
            clear: mix(self.clear, to.clear),
        }
    }

    /// The same so many centimetres before the wall, or behind it where that is below 0.
    pub(crate) fn out(self, cm: f64) -> Self {
        let stands = (f64::from(FLUSH) + cm * STEPS_PER_CM).round();
        Self {
            stands: stands.clamp(0.0, 255.0) as u8,
            ..self
        }
    }

    /// Adds it to the pictures of colour, of light and of roughness.
    fn add_to(self, [color, light, rough]: [&mut Vec<u8>; 3]) {
        let [red, green, blue] = self.own;
        color.extend([red, green, blue, 255]);
        let [red, green, blue] = self.given;
        light.extend([red, green, blue, 255]);
        rough.extend([self.stands, self.keeps, self.clear, 255]);
    }
}

/// A pixel that is neither glass nor lit.
fn matt(own: [u8; 3]) -> Dot {
    Dot {
        own,
        given: [0; 3],
        keeps: 255,
        stands: FLUSH,
        clear: 0,
    }
}

/// How much brighter one part of a wall is than the next, as a share. It is the same on both
/// sides of the picture, so that it goes on where the picture begins again.
fn patch(x: u32, y: u32) -> f64 {
    let turn = |across: f64, down: f64, from: f64| {
        let round = f64::from(FACADE_CELLS * CELL_PX);
        ((across * f64::from(x) + down * f64::from(y)) / round * TAU + from).sin()
    };
    (turn(3.0, 2.0, 0.3) + turn(-5.0, 7.0, 1.9) + turn(13.0, 4.0, 4.0) * turn(2.0, 11.0, 2.2))
        * (PATCHY / 3.0)
}

/// Paint of so much of the wall's colour, so much brighter or darker.
fn paint(keeps: u8, brighter: f64) -> Dot {
    shaded([keeps; 3], brighter)
}

/// A colour so much brighter or darker, neither glass nor lit.
pub(crate) fn shaded(own: [u8; 3], brighter: f64) -> Dot {
    matt(own.map(|channel| (f64::from(channel) * (1.0 + brighter)).clamp(0.0, 255.0) as u8))
}

/// Where a pixel is in a pane: how far from its left side and from its top, of how many each.
struct Within {
    across: (u32, u32),
    down: (u32, u32),
}

/// What a pane shows at a pixel, and the light it gives off: the sky in the glass, a blind
/// from above or curtains at its sides, and the shade of the wall round it.
fn pane(window: &Window, at: &Within) -> Dot {
    let share = |(from, of): (u32, u32)| f64::from(from) / f64::from(of.max(1));
    let (across, down) = (share(at.across), share(at.down));
    let is_blind = down < window.blind;
    let is_curtain = across.min(1.0 - across) < window.curtain;
    let own = if is_blind {
        // The slats of the blind.
        let slat = if at.down.0.is_multiple_of(4) {
            0.82
        } else {
            1.0
        };
        BLIND.map(|channel| f64::from(channel) * slat)
    } else if is_curtain {
        let fold = f64::from(at.across.0 % FOLD_PX) / f64::from(FOLD_PX);
        BLIND.map(|channel| f64::from(channel) * (0.72 + 0.26 * fold))
    } else {
        // The sky, and a slant of it that is brighter.
        let slant = (across + down * 0.6 + window.own).fract();
        let glint = if (0.42..0.58).contains(&slant) {
            14.0
        } else {
            0.0
        };
        GLASS.map(|channel| f64::from(channel) + SKY_IN_GLASS * (1.0 - down) + glint)
    };
    // The nearer to the wall over it and to its left, the more of the light is kept off.
    let near = |from: u32, reach: u32| 1.0 - f64::from(from.min(reach)) / f64::from(reach);
    let shade = near(at.down.0, REVEAL_PX.0).max(near(at.across.0, REVEAL_PX.1));
    let left = 1.0 - (1.0 - IN_REVEAL) * shade;
    // A blind lets through some of the light behind it, and so do curtains.
    let covered = is_blind || is_curtain;
    let seen = if covered {
        0.55
    } else {
        room(window, across, down)
    };
    let shines = window.lit * seen;
    let rough = if covered { BLIND_KEEPS } else { GLASS_KEEPS };
    Dot {
        own: own.map(|channel| (channel * left) as u8),
        given: ROOM_LIGHT.map(|channel| (channel * shines) as u8),
        keeps: (255.0 * rough) as u8,
        stands: FLUSH,
        // Shop windows are cut from the first, and have a real room behind them.
        clear: if covered || window.is_first {
            0
        } else {
            CLEAR + (f64::from(255 - CLEAR) * window.lit) as u8
        },
    }
}

/// How bright a lit room is at a place in its window, 0 to 1: brightest round its lamp, with
/// something dark that stands before its far wall, and a picture on that. The first room of all
/// is evenly lit, for shop windows are cut from it.
fn room(window: &Window, across: f64, down: f64) -> f64 {
    if window.is_first {
        return 1.0;
    }
    let lamp = (0.25 + 0.5 * window.own, 0.12);
    let away = hypot(across - lamp.0, (down - lamp.1) * 1.2);
    let wall = 0.38 + 0.62 * (1.0 - away / 0.9).clamp(0.0, 1.0).powi(2);
    let stands = (
        (window.own * 7.0).fract(),
        0.62 + 0.2 * (window.own * 13.0).fract(),
    );
    let hangs = ((window.own * 5.0).fract() * 0.6 + 0.2, 0.42);
    if (across - stands.0).abs() < 0.3 && down > stands.1 {
        wall * 0.3
    } else if (across - hangs.0).abs() < 0.1 && (down - hangs.1).abs() < 0.09 {
        wall * 0.5
    } else {
        wall
    }
}

/// Where in a window a pixel is, if it is within one `half` pixels to each side of the middle
/// of the bay and from `top` to `foot`.
fn in_window(at: &Spot, half: u32, (top, foot): (u32, u32)) -> Option<Within> {
    let left = CELL_PX / 2 - half;
    let is_in = (left..left + 2 * half).contains(&at.x) && (top..foot).contains(&at.y);
    is_in.then(|| Within {
        across: (at.x - left, 2 * half),
        down: (at.y - top, foot - top),
    })
}

/// How much darker a wall is under a sill `half` pixels to each side of the middle of the bay
/// that ends at `foot`, where rain runs off its ends, as a share.
fn streaked(at: &Spot, half: u32, foot: u32) -> f64 {
    let below = at.y.wrapping_sub(foot);
    let from_end = at.x.abs_diff(CELL_PX / 2).abs_diff(half);
    if below >= STREAK_PX || from_end > 6 {
        return 0.0;
    }
    let fades = 1.0 - f64::from(below) / f64::from(STREAK_PX);
    STREAKS * fades * (1.0 - f64::from(from_end) / 7.0)
}

/// A pixel of a front of boards: the lines between them, and a small window
/// with a white frame in some bays.
fn boards(window: &Window, at: &Spot) -> Dot {
    let glass = -GLASS_IN_CM[1];
    if !window.is_blank {
        if let Some(within) = in_window(at, 24, (36, 88)) {
            // A cross in the middle.
            let aside = at.x.abs_diff(CELL_PX / 2);
            if aside < 2 || within.down.0.abs_diff(26) < 2 {
                return paint(250, at.grain * 0.4).out(glass + FRAME_BEFORE_GLASS_CM);
            }
            return pane(window, &within).out(glass);
        }
        if let Some(frame) = in_window(at, 30, (30, 95)) {
            // Its sill stands out, and its edges catch the light.
            let is_edge = frame.across.0 == 0 || frame.down.0 == 0;
            let keeps = if frame.down.0 >= 62 { 222 } else { 246 };
            return paint(if is_edge { 255 } else { keeps }, 0.0).out(TRIM_OUT_CM);
        }
        if in_window(at, 30, (95, 98)).is_some() {
            return paint(150, 0.0);
        }
    }
    // The foot of each board stands out and shades the top of the next. Boards end somewhere.
    let board = at.y / BOARD_PX;
    let own = (f64::from(board) * 0.618_034 + window.own).fract();
    let is_end = at.x == (own * f64::from(CELL_PX)) as u32 && board.is_multiple_of(3);
    let keeps = match at.y % BOARD_PX {
        0 => 176,
        1 => 206,
        7 => 238,
        _ if is_end => 200,
        _ => 230,
    };
    // Each leans out from its top to its foot.
    let leans = f64::from(at.y % BOARD_PX) / f64::from(BOARD_PX - 1);
    paint(
        keeps,
        (own - 0.5) * BOARDS_APART + at.grain * 0.5 + at.patch,
    )
    .out(BOARD_OUT_CM * leans)
}

/// A pixel of a front of glass: a band of it with bars between the panes, and
/// a dark band under it that hides the floor.
fn glass(window: &Window, at: &Spot) -> Dot {
    let (x, y) = (at.x, at.y);
    if window.is_shut || !(12..104).contains(&y) {
        // Panels, with a joint between one and the next.
        let is_joint = x < 1 || x == CELL_PX / 2 || y == 104 || y == 11;
        return paint(if is_joint { 140 } else { 196 }, at.grain * 0.5 + at.patch)
            .out(if is_joint { -MORTAR_IN_CM } else { 0.0 });
    }
    let from_bar = x.min(CELL_PX - 1 - x);
    let from_middle = x.abs_diff(CELL_PX / 2);
    if from_bar < 4 || from_middle < 2 || !(14..=101).contains(&y) {
        // The bars stand out: one side is in the light.
        let is_lit = x == 3 || x == CELL_PX / 2 - 2 || y == 12;
        return paint(if is_lit { 168 } else { 118 }, 0.0)
            .out(FRAME_BEFORE_GLASS_CM - GLASS_IN_CM[2]);
    }
    let half = CELL_PX / 2;
    let within = Within {
        across: (if x < half { x - 4 } else { x - half - 2 }, half - 6),
        down: (y - 14, 88),
    };
    pane(window, &within).out(-GLASS_IN_CM[2])
}

/// A pixel of a front of brick: courses of it, and a tall window of many
/// panes with a stone over it.
fn brick(window: &Window, at: &Spot) -> Dot {
    let is_open = !window.is_shut;
    if let Some(within) = in_window(at, 30, (24, 100)).filter(|_| is_open) {
        let aside = at.x.abs_diff(CELL_PX / 2);
        let row = within.down.0 % 19;
        let is_bar = aside < 1 || aside == 15 || aside == 16 || (row < 2 && within.down.0 > 2);
        let is_frame = within.across.0 < 2 || within.across.0 >= 58 || within.down.0 < 2;
        let glass = -GLASS_IN_CM[3];
        return if is_bar || is_frame {
            paint(70, 0.0).out(glass + FRAME_BEFORE_GLASS_CM)
        } else {
            pane(window, &within).out(glass)
        };
    }
    let stone = in_window(at, 36, (12, 24)).or_else(|| in_window(at, 36, (100, 106)));
    if let Some(stone) = stone.filter(|_| is_open) {
        let is_foot = stone.down.0 + 1 == stone.down.1;
        let brighter = if is_foot { -0.2 } else { at.grain };
        return shaded([232, 226, 214], brighter).out(TRIM_OUT_CM);
    }
    let (across, high) = BRICK_PX;
    let course = at.y / high;
    let shifted = at.x + course % 2 * (across / 2);
    if at.y.is_multiple_of(high) || shifted.is_multiple_of(across) {
        return shaded(MORTAR, at.grain + at.patch).out(-MORTAR_IN_CM);
    }
    // Every brick was fired a little otherwise.
    let number = f64::from(shifted / across * 7 + course * 31) + window.own * 97.0;
    let fired = (number * 0.754_877).fract() - 0.5;
    let brighter = fired * BRICKS_APART + at.grain + at.patch;
    let streaks = if is_open { streaked(at, 36, 106) } else { 0.0 };
    shaded(BRICK, brighter - streaks)
}

/// A pixel of a front of stucco, with a framed window over a sill.
fn stucco(window: &Window, at: &Spot) -> Dot {
    let glass = -GLASS_IN_CM[0];
    let (x, y) = (at.x, at.y);
    if window.is_shut {
        return paint(255, at.grain + at.patch - GRAIN - PATCHY);
    }
    let (left, right) = PANE_ACROSS_PX;
    let (top, foot) = PANE_DOWN_PX;
    let within =
        |by: u32| (left - by..right + by).contains(&x) && (top - by..foot + by).contains(&y);
    if within(0) {
        let middle = (left + right) / 2;
        if window.bar && x.abs_diff(middle) < FRAME_PX / 2 + 1 {
            return paint(
                if x < middle {
                    FRAME_KEEPS + 20
                } else {
                    FRAME_KEEPS
                },
                0.0,
            )
            .out(glass + FRAME_BEFORE_GLASS_CM);
        }
        let place = Within {
            across: (x - left, right - left),
            down: (y - top, foot - top),
        };
        return pane(window, &place).out(glass);
    }
    if within(FRAME_PX) {
        // The outer edge of the frame lies in the shade of the wall.
        return paint(
            if within(FRAME_PX - 1) {
                FRAME_KEEPS
            } else {
                FRAME_KEEPS - 40
            },
            0.0,
        )
        .out(glass + FRAME_BEFORE_GLASS_CM);
    }
    let sill_foot = foot + FRAME_PX + SILL_PX;
    let beside_sill = (left - 2 * SILL_PX..right + 2 * SILL_PX).contains(&x);
    if beside_sill && (foot + FRAME_PX..sill_foot).contains(&y) {
        return paint(SILL_KEEPS, if y == foot + FRAME_PX { 0.12 } else { 0.0 }).out(SILL_OUT_CM);
    }
    if beside_sill && (sill_foot..sill_foot + 3).contains(&y) {
        return paint(200, 0.0);
    }
    if window.is_first && y < PLAIN_PX && x.abs_diff(CELL_PX / 2) < PLAIN_PX {
        return matt([255; 3]);
    }
    let half = (right - left) / 2 + 2 * SILL_PX;
    let darker = GRAIN + PATCHY + streaked(at, half, sill_foot);
    paint(255, at.grain + at.patch - darker)
}

/// A pixel of a wooden or metal frame round a pane, so many pixels thick, with bars across it at
/// `bars` pixels from its left side and from its top, or `None` where there is glass.
fn frame_of(within: &Within, thick: u32, bars: (&[u32], &[u32]), keeps: u8) -> Option<Dot> {
    let from_side = |(from, of): (u32, u32)| from.min(of.saturating_sub(from + 1));
    let is_frame = from_side(within.across) < thick || from_side(within.down) < thick;
    let is_bar = |from: u32, bars: &[u32]| bars.iter().any(|bar| from.abs_diff(*bar) < 1);
    let is_crossed = is_bar(within.across.0, bars.0) || is_bar(within.down.0, bars.1);
    (is_frame || is_crossed).then(|| paint(keeps, 0.0))
}

/// A pixel of hand-laid stucco: strokes of the trowel, and a small window deep in it, some
/// under an arch, with a sill of tiles.
fn arched(window: &Window, at: &Spot) -> Dot {
    let (x, y) = (f64::from(at.x), f64::from(at.y));
    let stroke =
        ((x * 0.11 + (y * 0.07).sin() * 2.0).sin() * (y * 0.13 + x * 0.03).cos()) * TROWELLED * 0.5;
    let wall = |darker: f64| paint(252, at.grain + at.patch + stroke - darker);
    if window.is_blank || window.is_shut {
        return wall(TROWELLED);
    }
    let ((left, right), (top, foot)) = ARCHED_PX;
    let glass = -GLASS_IN_CM[3] - 2.0;
    let half = (right - left) / 2;
    let middle = f64::midpoint(f64::from(left), f64::from(right));
    let is_arch = window.own < ARCHES;
    if let Some(within) = in_window(at, half, (top, foot)) {
        let bars = (&[half - 1, half][..], &[18, 37][..]);
        return frame_of(&within, 3, bars, 62)
            .map(|frame| frame.out(glass + FRAME_BEFORE_GLASS_CM))
            .unwrap_or_else(|| pane(window, &within).out(glass));
    }
    // The half round over it, and the wall that leans in round both.
    let above = f64::from(top) - y;
    let side = wall(TROWELLED + streaked(at, half + 6, foot + 7));
    if is_arch && above > 0.0 {
        // How much of the pixel is within the arch made so many pixels wider: its edge would
        // have steps in it otherwise.
        let within = |by: f64| {
            let (wide, high) = (f64::from(half) + by, f64::from(ARCH_PX) + by);
            let far = ((x + 0.5 - middle) / wide).hypot((above - 0.5) / high);
            ((1.0 - far) * wide.min(high) + 0.5).clamp(0.0, 1.0)
        };
        let frame = paint(62, 0.0).out(glass + FRAME_BEFORE_GLASS_CM);
        let is_bar = (x - middle).abs() < 1.0;
        let in_frame = if is_bar { 0.0 } else { within(-3.0) };
        if within(0.0) > 0.0 {
            let place = Within {
                across: (at.x.saturating_sub(left), 2 * half),
                down: (2, foot - top),
            };
            let inner = frame.toward(pane(window, &place).out(glass), in_frame);
            return side.toward(inner, within(0.0));
        }
    }
    if in_window(at, half + 6, (foot, foot + 7)).is_some() {
        // Tiles of clay side by side.
        let is_joint = at.x.is_multiple_of(8);
        return shaded([196, 116, 84], if is_joint { -0.3 } else { at.grain * 3.0 })
            .out(SILL_OUT_CM);
    }
    if !is_arch && in_window(at, half + 8, (top - 9, top)).is_some() {
        // A beam of dark wood.
        return paint(96, at.grain * 2.0).out(1.0);
    }
    side
}

/// A pixel of a front of shingles, with two windows side by side in a broad white frame.
fn shingled(window: &Window, at: &Spot) -> Dot {
    if !window.is_blank && !window.is_shut {
        for (left, right) in [(31, 62), (66, 97)] {
            let (top, foot) = (34, 88);
            if (left..right).contains(&at.x) && (top..foot).contains(&at.y) {
                let within = Within {
                    across: (at.x - left, right - left),
                    down: (at.y - top, foot - top),
                };
                // The upper sash has upright bars, the lower one is a single pane.
                let is_upper = within.down.0 < 20;
                let bars: &[u32] = if is_upper { &[10, 20] } else { &[] };
                let glass = -GLASS_IN_CM[1];
                return frame_of(&within, 2, (bars, &[20, 21]), 244)
                    .map(|frame| frame.out(glass + FRAME_BEFORE_GLASS_CM))
                    .unwrap_or_else(|| pane(window, &within).out(glass));
            }
        }
        // What lies over the frame is wider than it.
        let is_head = in_window(at, 41, (22, 28)).is_some();
        if is_head || in_window(at, 38, (28, 96)).is_some() {
            return paint(if is_head { 255 } else { 246 }, 0.0).out(TRIM_OUT_CM);
        }
        if in_window(at, 38, (96, 99)).is_some() {
            return paint(150, 0.0);
        }
    }
    let course = at.y / COURSE_PX;
    // Shingles are of many widths: every joint is a little beside its place.
    let shifted = at.x + course * 5 % SHINGLE_PX + CELL_PX;
    let column = shifted / SHINGLE_PX;
    let own = (f64::from(column) * 0.754_877 + f64::from(course) * 0.569_84).fract();
    let from_foot = COURSE_PX - 1 - at.y % COURSE_PX;
    let is_joint = shifted % SHINGLE_PX == (own * 3.0) as u32;
    let keeps = match from_foot {
        9 => 170,
        8 => 204,
        _ if is_joint => 186,
        _ => 228,
    };
    let leans = 1.0 - f64::from(from_foot) / f64::from(COURSE_PX - 1);
    paint(keeps, (own - 0.5) * 0.12 + at.grain + at.patch).out(BOARD_OUT_CM * leans)
}

/// A pixel of a wide front: smooth stucco with a low window from one end of the bay nearly to
/// the other, or upright slats of wood.
fn wide(window: &Window, at: &Spot) -> Dot {
    if window.is_shut {
        return paint(250, at.grain * 0.6 + at.patch - GRAIN - PATCHY);
    }
    if window.is_blank {
        let across = at.x % SLAT_PX;
        let own = (f64::from(at.x / SLAT_PX) * 0.618_034 + window.own).fract();
        return if across < 2 {
            shaded([70, 54, 42], 0.0).out(-2.0)
        } else {
            shaded(WOOD, (own - 0.5) * 0.18 + at.grain * 2.0).out(TRIM_OUT_CM)
        };
    }
    if let Some(within) = in_window(at, 50, (30, 78)) {
        let glass = -GLASS_IN_CM[2];
        // Two panes that slide, and a fixed one between.
        return frame_of(&within, 2, (&[25, 26, 74, 75], &[]), 74)
            .map(|frame| frame.out(glass + FRAME_BEFORE_GLASS_CM))
            .unwrap_or_else(|| pane(window, &within).out(glass));
    }
    if in_window(at, 54, (78, 82)).is_some() {
        return paint(196, 0.0).out(SILL_OUT_CM);
    }
    // A joint in the stucco where one storey ends.
    if at.y < 2 {
        return paint(204, 0.0).out(-MORTAR_IN_CM);
    }
    paint(250, at.grain * 0.6 + at.patch - GRAIN - PATCHY)
}

/// A pixel of a front of the thirties: ribs at the sides of the bay, a window of steel in many
/// panes, lines over it and a figure of angles under it.
fn deco(window: &Window, at: &Spot) -> Dot {
    let plain = |keeps: u8| paint(keeps, at.grain * 0.7 + at.patch);
    if window.is_shut {
        return plain(242);
    }
    let from_side = at.x.min(CELL_PX - 1 - at.x);
    if from_side < RIBS_PX {
        // Three flutes, one side of each in the light.
        let is_deep = from_side % 5 == 4;
        return plain(if is_deep { 200 } else { 252 }).out(if is_deep { 0.0 } else { 3.0 });
    }
    if let Some(within) = in_window(at, 28, (22, 86)) {
        let glass = -GLASS_IN_CM[0];
        let bars = (&[13, 27, 28, 42][..], &[15, 31, 47][..]);
        return frame_of(&within, 2, bars, 88)
            .map(|frame| frame.out(glass + FRAME_BEFORE_GLASS_CM))
            .unwrap_or_else(|| pane(window, &within).out(glass));
    }
    if in_window(at, 34, (86, 90)).is_some() {
        return plain(232).out(SILL_OUT_CM);
    }
    if (6..18).contains(&at.y) {
        // Lines that run round the building.
        let is_line = at.y % 4 < 2;
        return plain(if is_line { 255 } else { 208 }).out(if is_line { 2.0 } else { 0.0 });
    }
    if let Some(panel) = in_window(at, 28, (96, 122)) {
        // Angles in one another, like the rays of a low sun.
        let aside = at.x.abs_diff(CELL_PX / 2);
        let is_raised = (panel.down.0 + aside) % 9 < 4;
        return plain(if is_raised { 252 } else { 196 }).out(if is_raised { 1.5 } else { -1.0 });
    }
    plain(242)
}

/// How many storeys there are in a metre of a wall whose storeys are counted from one height to
/// another, both in metres.
fn storeys_per_m(floor_m: f64, height_m: f64) -> f64 {
    let over_m = height_m - floor_m;
    (over_m / STOREY_M).round().max(1.0) / over_m
}

/// The heights at which one storey of a building ends and the next begins, from below, in metres
/// above the foot of its walls. The storeys are counted from `floor_m` and its walls are
/// `height_m` high.
pub(crate) fn storey_floors_m(floor_m: f64, height_m: f64) -> Vec<f64> {
    if height_m.is_nan() || height_m < LOWEST_M {
        return Vec::new();
    }
    let floor_m = floor_m.min(height_m - LOWEST_M).max(0.0);
    let storey_m = 1.0 / storeys_per_m(floor_m, height_m);
    let count = ((height_m - floor_m) / storey_m).round() as u32;
    (1..count)
        .map(|storey| floor_m + f64::from(storey) * storey_m)
        .collect()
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
    /// How high the lowest storey that is wholly over the ground begins, in metres.
    floor_m: f64,
    /// How high the ground is at the wall's left end, and how much higher for each metre along
    /// it, or `None` where it is under all windows.
    ground: Option<(f64, f64)>,
}

impl WallWindows {
    /// The windows of a wall, or `None` for one too small to have any. Its storeys are counted
    /// from `floor_m`, in metres above its foot.
    /// `draw` is a number from 0 to 1 that differs between buildings, so
    /// that neighbours do not have the same rooms lit.
    pub(crate) fn on(
        front: Front,
        length_m: f64,
        (floor_m, height_m): (f64, f64),
        draw: f64,
        wall: usize,
    ) -> Option<Self> {
        if front == Front::Own {
            return None;
        }
        if length_m.is_nan() || length_m < SHORTEST_M || height_m.is_nan() || height_m < LOWEST_M {
            return None;
        }
        let bays = (length_m / BAY_M).round().max(1.0);
        let floor_m = floor_m.min(height_m - LOWEST_M).max(0.0);
        let down_per_m = storeys_per_m(floor_m, height_m);
        let storeys = (height_m * down_per_m - SEAM_CELLS).ceil();
        let (cells, high) = (f64::from(FACADE_CELLS), f64::from(front.storeys()));
        // The wall begins where it is cut the fewest times: anywhere that
        // leaves room for the rest of it before the picture ends.
        let begin =
            |count: f64, any: f64, cells: f64| any % ((count / cells).ceil() * cells - count + 1.0);
        Some(Self {
            front,
            from: (
                begin(bays, (draw * 1_009.0).floor() + wall as f64 * 3.0, cells),
                begin(storeys, (draw * 7_919.0).floor(), high),
            ),
            per_m: (bays / length_m, down_per_m),
            height_m,
            floor_m,
            ground: None,
        })
    }

    /// The boards or bricks of a wall that is too short for a window, or `None` for one with
    /// windows or with next to no length.
    pub(crate) fn narrow(
        front: Front,
        length_m: f64,
        heights_m: (f64, f64),
        draw: f64,
        wall: usize,
    ) -> Option<Self> {
        if !(NARROWEST_M..SHORTEST_M).contains(&length_m) {
            return None;
        }
        // As a piece of a wall one bay long.
        Self::on(front, BAY_M, heights_m, draw, wall).map(Self::shut)
    }

    /// The same where the ground is so high at the wall's left end and at its right end, in
    /// metres above its foot. What is under its foot is in the ground too.
    pub(crate) fn on_ground(self, (left_m, right_m): (f64, f64), length_m: f64) -> Self {
        // The storey under the lowest whole one goes on below the foot of the wall.
        let storeys = (self.height_m * self.per_m.1 - SEAM_CELLS).ceil();
        let foot_m = (self.height_m - storeys / self.per_m.1).min(0.0);
        let is_high = left_m.max(right_m).max(0.0) > foot_m + TO_SILL_M && length_m > 0.0;
        Self {
            ground: is_high.then(|| (left_m, (right_m - left_m) / length_m)),
            ..self
        }
    }

    /// The same wall with no windows at all, but with its boards or bricks.
    pub(crate) fn shut(self) -> Self {
        self.on_ground((f64::MAX, f64::MAX), 1.0)
    }

    /// How high the lowest storey that is wholly over the ground begins, in metres.
    pub(crate) fn floor_m(&self) -> f64 {
        self.floor_m
    }

    /// Whether a window would be in the ground, by its bay and storey in the picture.
    fn is_in_ground(&self, bay: f64, storey: f64) -> bool {
        self.ground.is_some_and(|(from_m, slope)| {
            let foot_m = self.height_m - (storey + 1.0 - self.from.1) / self.per_m.1;
            let at = |cell: f64| from_m + slope * (cell - self.from.0) / self.per_m.0;
            at(bay + 0.2).max(at(bay + 0.8)).max(0.0) > foot_m + TO_SILL_M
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
    pub(crate) fn pieces(&self, (start, end, low, high): Piece) -> Vec<Laid> {
        let (first, last) = (self.cell(start, high), self.cell(end, low));
        let mut pieces = Vec::new();
        // The storeys that are not all over the ground are done one by one.
        let bays = || whole_cells(first.0, last.0);
        let has_shut = |storey: f64| bays().any(|bay| self.is_in_ground(bay, storey));
        let lowest = whole_cells(first.1, last.1).find(|storey| has_shut(*storey));
        let open_to = lowest.map_or(last.1, |storey| storey.max(first.1));
        if open_to > first.1 || lowest.is_none() {
            self.add_open(&mut pieces, first, (last.0, open_to));
        }
        for storey in lowest
            .into_iter()
            .flat_map(|from| whole_cells(from, last.1))
        {
            let (top, foot) = (storey.max(first.1), (storey + 1.0).min(last.1));
            let mut left = first.0;
            for bay in bays() {
                let right = (bay + 1.0).min(last.0);
                let is_shut = self.is_in_ground(bay, storey);
                let goes_on = right < last.0 - SEAM_CELLS
                    && self.is_in_ground(bay + 1.0, storey) == is_shut
                    && !(is_shut && right - left > f64::from(BARE_CELLS) - 1.0);
                if goes_on {
                    continue;
                }
                if is_shut {
                    self.add_shut(&mut pieces, (left, top), (right, foot));
                } else {
                    self.add_open(&mut pieces, (left, top), (right, foot));
                }
                left = right;
            }
        }
        pieces
    }

    /// Where the glass of each window is on a wall so many metres long, bay by bay from its left
    /// end and storey by storey from its top.
    pub(crate) fn panes(&self, length_m: f64) -> Vec<Piece> {
        let last = self.cell(length_m, 0.0);
        let cell = f64::from(CELL_PX);
        let turned = |cell: f64, of: u32| cell.rem_euclid(f64::from(of)) as usize;
        let mut panes = Vec::new();
        for storey in whole_cells(self.from.1, last.1) {
            for bay in whole_cells(self.from.0, last.0) {
                let is_blank = is_blank(
                    self.front,
                    turned(bay, FACADE_CELLS),
                    turned(storey, self.front.storeys()),
                );
                if is_blank || self.is_in_ground(bay, storey) {
                    continue;
                }
                for ((left, right), (top, foot)) in self.front.glass_px() {
                    let along = |px: u32| (bay + f64::from(px) / cell - self.from.0) / self.per_m.0;
                    let up = |px: u32| {
                        self.height_m - (storey + f64::from(px) / cell - self.from.1) / self.per_m.1
                    };
                    // The lowest storey may be cut off by the foot of the wall.
                    if up(*foot) > 0.0 {
                        panes.push((along(*left), along(*right), up(*foot), up(*top)));
                    }
                }
            }
        }
        panes
    }

    /// Adds a piece from one place in the picture to another, in cells, without windows and of
    /// one storey at most.
    fn add_shut(&self, pieces: &mut Vec<Laid>, (left, top): Plan, (right, foot): Plan) {
        let from = f64::from(self.front.number() * BARE_CELLS);
        let (first_bay, storey) = ((left + SEAM_CELLS).floor(), (top + SEAM_CELLS).floor());
        let edge = f64::from(BARE_EDGE_PX) / f64::from(CELL_PX);
        let within = |cells: f64, of: f64| {
            let share = (cells / of).clamp(0.0, 1.0);
            edge + share * (of - 2.0 * edge)
        };
        let uv = |x: f64, y: f64| {
            cell_uv(
                from + within(x - first_bay, f64::from(BARE_CELLS)),
                f64::from(BARE_ROW) + within(y - storey, 1.0),
            )
        };
        pieces.push(self.laid((left, top), (right, foot), &uv));
    }

    /// A piece from one place in the picture to another, in cells, with the texture coordinates
    /// that `uv` gives its corners.
    fn laid(
        &self,
        (left, top): Plan,
        (right, foot): Plan,
        uv: &dyn Fn(f64, f64) -> [f32; 2],
    ) -> Laid {
        let along = |x: f64| (x - self.from.0) / self.per_m.0;
        let up = |y: f64| self.height_m - (y - self.from.1) / self.per_m.1;
        (
            (along(left), along(right), up(foot), up(top)),
            [
                uv(left, foot),
                uv(right, foot),
                uv(right, top),
                uv(left, top),
            ],
        )
    }

    /// Adds the pieces from one place in the picture to another, in cells, with windows.
    fn add_open(&self, pieces: &mut Vec<Laid>, first: Plan, last: Plan) {
        let (bays, storeys) = (f64::from(FACADE_CELLS), f64::from(self.front.storeys()));
        // Where the picture begins again, in cells, between two places.
        let seams = |from: f64, to: f64, cells: f64| {
            let inner = (1..)
                .map(|turn| ((from / cells).floor() + f64::from(turn)) * cells)
                .take_while(|seam| *seam < to - SEAM_CELLS)
                .filter(|seam| *seam > from + SEAM_CELLS)
                .collect::<Vec<f64>>();
            [vec![from], inner, vec![to]].concat()
        };
        let (across, down) = (
            seams(first.0, last.0, bays),
            seams(first.1, last.1, storeys),
        );
        let corner = self.front.corner();
        for sides in across.windows(2) {
            for levels in down.windows(2) {
                let ([left, right], [top, foot]) = (sides, levels) else {
                    continue;
                };
                // The turn of the picture the middle of the piece is in.
                let turn =
                    |a: f64, b: f64, cells: f64| (f64::midpoint(a, b) / cells).floor() * cells;
                let (turn_x, turn_y) = (turn(*left, *right, bays), turn(*top, *foot, storeys));
                let uv = |x: f64, y: f64| {
                    cell_uv(
                        x - turn_x + f64::from(corner.0),
                        y - turn_y + f64::from(corner.1),
                    )
                };
                pieces.push(self.laid((*left, *top), (*right, *foot), &uv));
            }
        }
    }
}

/// The whole cells between two places, by where each begins.
fn whole_cells(from: f64, to: f64) -> impl Iterator<Item = f64> {
    let first = (from + SEAM_CELLS).floor();
    let last = (to - SEAM_CELLS).ceil();
    (0..)
        .map(move |step| first + f64::from(step))
        .take_while(move |cell| *cell < last)
}

/// A place in the picture, in cells across and down.
type Plan = (f64, f64);

/// A piece of a wall and the texture coordinates of its corners.
type Laid = (Piece, [[f32; 2]; 4]);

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
        let (side, high) = (pictures.width_px as usize, pictures.height_px as usize);
        assert_eq!(pictures.color.len(), side * high * 4);
        assert_eq!(pictures.light.len(), pictures.color.len());
        let at = |picture: &[u8], uv: [f32; 2]| {
            let x = (uv[0] * side as f32) as usize;
            let y = (uv[1] * high as f32) as usize;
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
            assert_eq!(at(&pictures.rough[2..], uv), 0);
        }
        // Every window is darker than the wall, and some are lit.
        let cells = FACADE_CELLS as usize;
        let middle = |cell: usize| {
            [
                ((cell % cells) as f32 + 0.4) / ALL_CELLS as f32,
                ((cell / cells) as f32 + 0.65) / CELLS_DOWN as f32,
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
    fn rooms_are_seen_through_some_windows_but_not_through_those_of_shops() {
        let pictures = facade_pictures();
        let wide = pictures.width_px as usize;
        let cell = wide / PICTURE_CELLS[0] as usize;
        let clear = |place: usize| pictures.rough[place * 4 + 2];
        let all = wide * pictures.height_px as usize;
        let (dark, lit) = (0..all).fold((0, 0), |(dark, lit), place| match clear(place) {
            CLEAR => (dark + 1, lit),
            it if it > CLEAR => (dark, lit + 1),
            _ => (dark, lit),
        });
        assert!(dark > all / 50 && lit > all / 50, "{dark} {lit} of {all}");
        assert!((dark + lit) * 2 < all);
        // The first window is what those of shops are cut from.
        let first = (0..cell).flat_map(|down| (0..cell).map(move |along| down * wide + along));
        assert!(first.into_iter().all(|place| clear(place) == 0));
    }

    #[test]
    fn a_whole_number_of_bays_and_storeys_fits_a_wall() {
        let on =
            |length_m, height_m| WallWindows::on(Front::Glass, length_m, (0.0, height_m), 0.37, 2);
        let windows = on(20.0, 9.0).unwrap();
        let (start, end) = (windows.cell(0.0, 9.0), windows.cell(20.0, 0.0));
        assert!((end.0 - start.0 - 6.0).abs() < 1e-9, "{start:?} {end:?}");
        assert!((end.1 - start.1 - 3.0).abs() < 1e-9, "{start:?} {end:?}");
        assert!(on(1.0, 9.0).is_none());
        assert!(on(f64::NAN, 9.0).is_none());
    }

    #[test]
    fn a_wall_too_short_for_a_window_has_the_boards_of_its_front_at_their_own_size() {
        let on = |length_m| WallWindows::narrow(Front::Shingled, length_m, (0.0, 6.6), 0.37, 2);
        assert!(on(0.1).is_none() && on(SHORTEST_M).is_none());
        let wall = on(1.6).unwrap();
        assert_eq!(wall.panes(1.6), []);
        let pieces = wall.pieces((0.0, 1.6, 0.0, 6.6));
        assert_eq!(pieces.len(), 2);
        let across = f64::from(pieces[0].1[1][0] - pieces[0].1[0][0]) * f64::from(ALL_CELLS);
        // Half a bay of the two that are drawn without windows, less their edges.
        assert!((across - 0.5).abs() < 0.05, "{across}");
    }

    #[test]
    fn a_long_wall_is_cut_so_that_each_piece_stays_in_the_picture_of_its_front() {
        for front in Front::ALL {
            let windows = WallWindows::on(front, 70.0, (0.0, 60.0), 0.37, 1).unwrap();
            let pieces = windows.pieces((0.0, 70.0, 0.0, 60.0));
            // Three across, and as many down as there are turns of the picture.
            assert_eq!(pieces.len() % 3, 0, "{front:?}: {}", pieces.len());
            let area: f64 = pieces
                .iter()
                .map(|((start, end, low, high), _)| (end - start) * (high - low))
                .sum();
            assert!((area - 4_200.0).abs() < 1e-6, "{area}");
            let corner = front.corner();
            let from = cell_uv(f64::from(corner.0), f64::from(corner.1));
            for uv in pieces.iter().flat_map(|(_, uvs)| uvs) {
                for side in 0..2 {
                    let within = uv[side] - from[side];
                    let high = f64::from(front.storeys()) / f64::from(CELLS_DOWN);
                    let most = [0.5, high as f32][side];
                    assert!((-1e-5..=most + 1e-5).contains(&within), "{front:?} {uv:?}");
                }
            }
        }
    }

    #[test]
    fn windows_that_would_be_in_the_ground_are_left_out() {
        for front in Front::ALL {
            // The ground rises 5 m along a wall 32 m long, whose storeys start over all of it.
            let whole = (0.0, 32.0, 0.0, 15.0);
            let windows = WallWindows::on(front, 32.0, (5.0, 15.0), 0.37, 1).unwrap();
            let (_, storey_m) = windows.cell_m();
            assert!((storey_m - 10.0 / 3.0).abs() < 1e-9);
            let level = windows.pieces(whole);
            let sloped = windows.on_ground((0.0, 5.0), 32.0).pieces(whole);
            assert!(sloped.len() > level.len());
            let area = |pieces: &[Laid]| -> f64 {
                let of = |((start, end, low, high), _): &Laid| (end - start) * (high - low);
                pieces.iter().map(of).sum()
            };
            assert!((area(&sloped) - 32.0 * 15.0).abs() < 1e-6);
            let bare = cell_uv(0.0, f64::from(BARE_ROW))[1];
            let (shut, open): (Vec<Laid>, Vec<Laid>) =
                sloped.iter().partition(|(_, uvs)| uvs[0][1] > bare);
            assert!(!shut.is_empty());
            for ((start, end, low, _), _) in &open {
                assert!(
                    low + TO_SILL_M + 5.0 / 32.0 * 0.7 >= start / 32.0 * 5.0,
                    "{low} {end}"
                );
            }
            for ((_, end, low, high), uvs) in &shut {
                assert!(*low < end / 32.0 * 5.0 && high - low < storey_m + 1e-6);
                let from = uvs.iter().map(|uv| uv[0]).fold(f32::MAX, f32::min);
                let to = uvs.iter().map(|uv| uv[0]).fold(f32::MIN, f32::max);
                assert!(to - from <= 0.125 && (from * 8.0).floor() == (to * 8.0 - 1e-3).floor());
            }
        }
    }

    #[test]
    fn a_storey_cut_off_by_the_foot_of_the_wall_has_no_windows() {
        // The storeys are counted from 1.2 m up, over a wall on level ground.
        let on = WallWindows::on(Front::Arched, 20.0, (1.2, 7.8), 0.37, 1).unwrap();
        let whole = (0.0, 20.0, 0.0, 7.8);
        let bare = cell_uv(0.0, f64::from(BARE_ROW))[1];
        // How low the picture with its windows goes.
        let windows_to = |on: WallWindows| -> f64 {
            let pieces = on.pieces(whole).into_iter();
            let open = pieces.filter(|(_, uvs)| uvs[0][1] <= bare);
            open.map(|((_, _, low, _), _)| low).fold(f64::MAX, f64::min)
        };
        assert!(windows_to(on).abs() < 1e-9);
        assert!((windows_to(on.on_ground((0.0, 0.0), 20.0)) - 1.2).abs() < 1e-9);
        // Where nothing is cut off, nothing changes.
        let level = WallWindows::on(Front::Arched, 20.0, (0.0, 7.8), 0.37, 1).unwrap();
        assert_eq!(
            level.on_ground((0.0, 0.3), 20.0).pieces(whole),
            level.pieces(whole)
        );
    }

    #[test]
    fn a_shed_has_walls_of_boards_or_stucco_and_no_window() {
        assert!(is_shed(Purpose::Other, 3.2, 12.0) && !is_shed(Purpose::Church, 3.2, 12.0));
        assert!(!is_shed(Purpose::Other, 7.0, 12.0) && !is_shed(Purpose::Other, 3.2, 90.0));
        let bare = cell_uv(0.0, f64::from(BARE_ROW))[1];
        for front in [Front::Boards, Front::Stucco] {
            let wall = WallWindows::on(front, 5.0, (0.0, 3.2), 0.37, 1).unwrap();
            let pieces = wall.shut().pieces((0.0, 5.0, 0.0, 3.2));
            assert!(!pieces.is_empty());
            // Well clear of the roofs' tiles, which are over it in the picture.
            let clear = f64::from(BARE_EDGE_PX) / f64::from(CELL_PX * CELLS_DOWN);
            assert!(
                pieces
                    .iter()
                    .flat_map(|(_, uvs)| uvs)
                    .all(|uv| f64::from(uv[1] - bare) > clear - 1e-6)
            );
        }
    }

    #[test]
    fn a_house_is_of_boards_or_stucco_and_towers_are_of_glass_or_stucco() {
        let mut seen = std::collections::BTreeMap::<String, u32>::new();
        let mut boards = 0;
        for step in 0..200 {
            let draw = f64::from(step) / 200.0 + 0.001;
            let house = Front::of((Purpose::Other, Style::Plain), 6.0, 150.0, draw);
            assert!(matches!(house, Front::Boards | Front::Stucco));
            boards += u32::from(house == Front::Boards);
            let mansion = Front::of((Purpose::House, Style::Plain), 11.0, 900.0, draw);
            assert!(matches!(mansion, Front::Boards | Front::Stucco));
            let tower = Front::of((Purpose::Other, Style::Plain), 60.0, 900.0, draw);
            assert!(matches!(tower, Front::Glass | Front::Stucco));
            let block = Front::of((Purpose::Other, Style::Plain), 12.0, 500.0, draw);
            *seen.entry(format!("{block:?}")).or_default() += 1;
        }
        assert!((60..120).contains(&boards), "{boards}");
        assert_eq!(seen.len(), 3, "{seen:?}");
        assert!(seen["Stucco"] > 80, "{seen:?}");
    }
}
