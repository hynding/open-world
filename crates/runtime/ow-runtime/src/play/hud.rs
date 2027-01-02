//! What the player sees over the scene while playing: the task in hand,
//! health and stamina, speed, a prompt and a small map.

use crate::dates::local_hours;
use ow_built::{Road, RoadKind};
use ow_geo::{GeoRect, Geodetic};
use ow_port_platform::Viewport;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::{FlownRigging, PlayerActivity, PlayerStatus, Police};
use std::sync::Arc;

/// How far the line of how an aeroplane is rigged is from the one of its speed, or from the
/// map, in logical pixels.
const RIGGED_APART_PX: f32 = 30.0;
/// Soreness below this, of 255, is not worth a word.
const WORTH_SAYING: u8 = 20;
/// Soreness from this, of 255, is a bad hurt.
const BADLY: u8 = 150;
/// The side of the map in pixels.
const MAP_SIDE_PX: u32 = 168;
/// How far the map reaches from the player to its edge, in metres.
const MAP_RANGE_M: f64 = 260.0;
/// How many frames pass between redraws of the map.
const MAP_REDRAW_FRAMES: u32 = 6;
/// The radius used to turn angles on the globe into metres on the map.
const EARTH_RADIUS_M: f64 = 6_378_137.0;
/// The gap between the interface and the edge of the screen, in logical pixels.
const MARGIN_PX: f32 = 14.0;
/// The height of ordinary interface text, in logical pixels.
const TEXT_PX: f32 = 18.0;
/// The room between the way to a place and the bus that goes there, in pixels.
const GUIDE_GAP_PX: f32 = 8.0;

/// The colours of the small map, as red, green, blue and alpha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Palette {
    land: [u8; 4],
    water: [u8; 4],
    road: [u8; 4],
    main_road: [u8; 4],
    path: [u8; 4],
    /// The way to a place the player asked for.
    way: [u8; 4],
    /// Other things of note.
    mark: [u8; 4],
    /// The tick where north is.
    north: [u8; 4],
}

impl Palette {
    /// Those of the land as it is.
    const USUAL: Self = Self {
        land: [46, 54, 48, 215],
        water: [38, 66, 98, 215],
        road: [150, 150, 146, 255],
        main_road: [222, 206, 150, 255],
        path: [110, 120, 104, 255],
        way: [40, 210, 255, 255],
        mark: [214, 40, 34, 255],
        north: [240, 70, 60, 255],
    };
    /// Those that nobody confuses, whichever colours they see: the land and its roads go
    /// from black to white, and only what is looked for has a colour.
    const EASY: Self = Self {
        land: [10, 12, 14, 235],
        water: [0, 78, 180, 235],
        road: [158, 158, 158, 255],
        main_road: [255, 255, 255, 255],
        path: [88, 88, 88, 255],
        way: [255, 214, 0, 255],
        mark: [230, 70, 0, 255],
        north: [255, 214, 0, 255],
    };
}

const RIM: [u8; 4] = [235, 235, 235, 255];
const PLAYER: [u8; 4] = [255, 255, 255, 255];
/// How wide a character of the HUD's text is, as a share of its size.
const GLYPH_WIDTH_SHARE: f32 = 0.6;
/// The same for an Arabic letter among others.
const ARABIC_WIDTH_SHARE: f32 = 0.5;
/// How much room there is right of the middle for what the player is told, before the
/// time and the weather, in logical pixels.
const TOLD_ROOM_PX: f32 = 250.0;
/// How much room the time and the weather take at the right, in logical pixels.
const CLOCK_ROOM_PX: f32 = 260.0;
/// How far down the screen what is told, the money and the time and weather reach, in
/// logical pixels. No name in the world is written there.
pub(crate) const TOP_LINES_PX: f32 = 2.0 * MARGIN_PX + 2.0 * TEXT_PX + 4.0;
/// How far a line in the lower middle keeps from the small map, or from the side of the
/// window, in logical pixels.
const BESIDE_MAP_PX: f32 = 8.0;
/// How far from the left the small map ends where it is at the left, with a little room, in
/// logical pixels.
pub(crate) const MAP_ENDS_PX: f32 = MARGIN_PX + MAP_SIDE_PX as f32 + BESIDE_MAP_PX;
/// How far apart the outer ends of the bars of health and stamina are, in logical pixels.
const BARS_WIDE_PX: f32 = 320.0;
/// How far up something is tried next where a button is in the way, in logical pixels.
const STEP_UP_PX: f32 = 8.0;
/// And for words, which a gap of a line is enough for.
const WORDS_UP_PX: f32 = 2.0;
/// The least room beside buttons that words are broken for, in logical pixels.
const LEAST_BESIDE_PX: f32 = 300.0;
/// How far over the middle of a window a notice about the session begins when it is one line, in
/// logical pixels: clear of what is offered over the bars of a low window.
const NOTICE_OVER_PX: f32 = 36.0;
/// How many lines of a longer one go up from there. The rest go down, as the lines of a long list
/// of servers must.
const NOTICE_LINES_UP: usize = 3;
/// A line is not broken for less room than this, in logical pixels.
const LEAST_ROOM_PX: f32 = 120.0;
/// The least width, in logical pixels, in which what was said is broken to stand beside the bars.
const LEAST_TALK_PX: f32 = 200.0;
/// How small a line is written at the least that is too long for the window, as a share of the
/// usual size.
const LEAST_SHRUNK: f32 = 0.5;
/// And beside the buttons of a touch screen, before it goes elsewhere.
const LEAST_BESIDE_BUTTONS: f32 = 0.8;
/// A window narrower than this is a phone's held upright, in logical pixels.
const UPRIGHT_PX: f32 = 480.0;
/// One narrower than this is a phone's, held either way.
const PHONE_PX: f32 = 960.0;
/// The size a task is written in held upright, in logical pixels.
const TASK_UPRIGHT_PX: f32 = 16.0;
/// How many lines it may take there, and the size it is written in where it takes more.
const TASK_LINES_UPRIGHT: f32 = 3.0;
const LONG_TASK_UPRIGHT_PX: f32 = 13.0;
/// How small what is told at the top is written there, as a share of its size, and broken.
const TOLD_UPRIGHT: f32 = 0.65;
/// And how long it may be to stay there, in characters.
const TOLD_UPRIGHT_CHARS: usize = 76;
/// How long the small map's sides are at most on a small phone held upright, in logical pixels.
pub(crate) const MAP_UPRIGHT_PX: u32 = 128;
/// The shares of their size that words between a touch screen's buttons are tried at.
const SMALLER: [f32; 5] = [1.0, 0.86, 0.73, 0.64, 0.56];
/// Below this share sentences that have lines of their own are run together.
const RUN_TOGETHER_BELOW: f32 = 0.8;
/// A board of letters that begins lower than this, in logical pixels, leaves room for a list.
const LOW_BOARD_PX: f32 = 200.0;
/// How much nearer the bars of health and stamina they are then, in logical pixels.
const CLOSER_PX: f32 = 18.0;
/// What stands between something told and the key for it, in every language.
const KEY_TOLD: &str = "   (";
/// How far one line lies over the next, as a share of the size of its letters.
const LINE_SHARE: f32 = 1.3;
/// A prompt longer than this is split at its sentences, in characters.
const PROMPT_LINE_CHARS: usize = 44;
/// The height of a line of an open list, in logical pixels.
const PANEL_LINE_PX: f32 = 26.0;
/// How far down the screen an open list starts, in logical pixels.
const PANEL_TOP_PX: f32 = 150.0;
/// And where a touch screen's buttons are shown, which may be a phone's: ten
/// lines have to fit.
const HIGH_PANEL_TOP_PX: f32 = 92.0;
/// How many lines of a list fit under what stands there on such a screen. A longer one starts
/// higher up, and covers the news.
const LINES_FIT: usize = 10;
/// Below how much height a window is laid out like a phone's screen, in logical
/// pixels.
const LOW_SCREEN_PX: f32 = 480.0;
/// A window narrower than this, in logical pixels, has no room for a list beside the map.
const NARROW_SCREEN_PX: f32 = 480.0;
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// How far above the bottom of the window talk begins, in pixels: clear
/// of the credits.
const TALK_ABOVE_PX: f32 = 60.0;
/// How many characters of what is being typed to say are shown.
const SAY_SHOWN: usize = 48;
/// How far above the bottom edge the line about voices is, in pixels:
/// under the talk and over the data credit.
const VOICE_ABOVE_PX: f32 = 38.0;
/// How many things said are shown at once.
const TALK_LINES: usize = 5;
/// The line of a list the mark is at, which has a sign before it as well.
const MARKED_LINE: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const SOFT: [f32; 4] = [0.9, 0.9, 0.86, 0.95];

/// How far down the screen the small map is where the bottom right corner is
/// taken, in logical pixels.
const HIGH_MAP_TOP_PX: f32 = 96.0;
/// How far over it the speed is there: lower on such a screen it would lie over the bars and
/// what the player is offered.
const SPEED_OVER_MAP_PX: f32 = 26.0;
/// How much farther down both go to clear the bar of a task and the share over it, in logical
/// pixels.
const UNDER_BAR_PX: f32 = 34.0;

/// How long a bar is drawn, in logical pixels.
pub(crate) const BAR_WIDE_PX: f32 = 140.0;
/// How far down the screen the lines of the task begin at most, in logical pixels.
const TASK_ENDS_PX: f32 = 60.0;

/// How tall a bar is with the words over it, in logical pixels.
fn size_of_bar_px(scale: f32) -> f32 {
    TEXT_PX * 1.6 * scale
}

/// How wide a character is drawn, as a share of the size of its text. Arabic letters join
/// and are narrower than the others, and the marks over them take no room.
fn width_share(c: char) -> f32 {
    match c {
        '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{200e}' | '\u{200f}' => 0.0,
        '\u{600}'..='\u{6ff}' => ARABIC_WIDTH_SHARE,
        _ => GLYPH_WIDTH_SHARE,
    }
}

/// About how wide a line of text is drawn, in logical pixels.
pub(crate) fn text_width_px(text: &str, size_px: f32) -> f32 {
    text.chars().map(width_share).sum::<f32>() * size_px
}

/// How far from the right edge of a window what is at its lower right reaches, such as the small
/// map and the speed over it, between two heights. All are in logical pixels, and the heights are
/// counted from the bottom down, so less than nothing.
fn low_right_px(widgets: &[PlacedWidget], top_px: f32, bottom_px: f32) -> f32 {
    widgets
        .iter()
        .filter(|placed| placed.anchor == Anchor::BottomRight)
        .filter_map(|placed| {
            let (wide_px, tall_px) = match &placed.widget {
                Widget::Image {
                    width_px,
                    height_px,
                    ..
                } => (*width_px as f32, *height_px as f32),
                Widget::Text { text, size_px, .. } => {
                    (text_width_px(text, *size_px), size_px * LINE_SHARE)
                }
                _ => return None,
            };
            let ends_px = placed.offset_px[1];
            (top_px < ends_px && bottom_px > ends_px - tall_px)
                .then_some(wide_px - placed.offset_px[0])
        })
        .fold(0.0, f32::max)
}

/// How far across a window `high_px` logical pixels high the lines at its left reach, such as
/// those of an open list, where a notice in its middle stands: 0 where there are none.
fn lines_end_px(widgets: &[PlacedWidget], high_px: f32) -> f32 {
    let of_text = |placed: &PlacedWidget, anchor: Anchor| match &placed.widget {
        Widget::Text { text, size_px, .. } if placed.anchor == anchor => {
            Some((placed.offset_px, text_width_px(text, *size_px), *size_px))
        }
        _ => None,
    };
    let notice = widgets
        .iter()
        .find_map(|placed| of_text(placed, Anchor::Center));
    let Some(([_, over_px], _, size_px)) = notice else {
        return 0.0;
    };
    let line_px = size_px * LINE_SHARE;
    let top_px = 0.5 * high_px + over_px - NOTICE_LINES_UP as f32 * line_px;
    let bottom_px = 0.5 * high_px + over_px + line_px;
    widgets
        .iter()
        .filter_map(|placed| of_text(placed, Anchor::TopLeft))
        .filter(|([_, y_px], _, tall_px)| *y_px < bottom_px && y_px + tall_px > top_px)
        .map(|([x_px, _], long_px, _)| x_px + long_px)
        .fold(0.0, f32::max)
}

/// How far to the right and down the small map reaches where it stands at the top left, in
/// logical pixels.
fn map_corner_px(widgets: &[PlacedWidget]) -> Option<[f32; 2]> {
    widgets
        .iter()
        .find_map(|placed| match (placed.anchor, &placed.widget) {
            (
                Anchor::TopLeft,
                Widget::Image {
                    width_px,
                    height_px,
                    ..
                },
            ) => Some([
                placed.offset_px[0] + *width_px as f32,
                placed.offset_px[1] + *height_px as f32,
            ]),
            _ => None,
        })
}

/// About how wide the widest line of a text is drawn, in logical pixels.
fn block_width_px(text: &str, size_px: f32) -> f32 {
    (text.lines())
        .map(|line| text_width_px(line, size_px))
        .fold(0.0, f32::max)
}

/// The start of a line that has more to it, with dots in place of the rest:
/// as many whole words as there is room for, in logical pixels.
fn cut_to(line: &str, room_px: f32, size_px: f32) -> String {
    const DOTS: &str = "...";
    let mut kept = line;
    while text_width_px(kept, size_px) + text_width_px(DOTS, size_px) > room_px {
        match kept.rsplit_once(' ') {
            Some((start, _)) => kept = start,
            None => break,
        }
    }
    format!("{kept}{DOTS}")
}

/// How far down the screen a list of so many lines starts, in logical pixels.
fn panel_top_px(crowded: bool, lines: usize) -> f32 {
    if crowded {
        let above = lines.saturating_sub(LINES_FIT) as f32;
        (HIGH_PANEL_TOP_PX - PANEL_LINE_PX * above).max(MARGIN_PX)
    } else {
        PANEL_TOP_PX
    }
}

/// Which line of an open list is at a distance from the top of the screen in
/// logical pixels, counted from 0. `crowded` is as in [`Hud::set_crowded`], and the list has
/// `lines`.
pub(crate) fn panel_line_at_px(y_px: f32, crowded: bool, lines: usize) -> Option<usize> {
    let line = (y_px - panel_top_px(crowded, lines)) / PANEL_LINE_PX;
    (line >= 0.0).then_some(line as usize)
}

/// How far down the middle of a line of an open list on a touch screen is, in
/// logical pixels.
#[cfg(test)]
pub(crate) fn panel_line_middle_px(line: usize, lines: usize) -> f32 {
    panel_top_px(true, lines) + PANEL_LINE_PX * (line as f32 + 0.5)
}

/// What a sign on the small map stands for. Each has a shape of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapShape {
    /// Someone the player is together with: a disc.
    Friend,
    /// A place marked for the group: a square on its corner.
    Mark,
    /// Where the player is asked to go: a ring.
    Goal,
}

/// Something the small map shows also where it is beyond its edge: there it stands at the
/// rim, on the side it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapSign {
    /// Where it is.
    pub at: Geodetic,
    /// What it stands for.
    pub shape: MapShape,
}

/// How far from its middle a sign on the small map reaches, in the map's pixels.
const SIGN_REACH_PX: i32 = 5;
/// How far inside the edge of the small map signs beyond it stand, in the map's pixels.
const SIGN_RIM_PX: f32 = 9.0;
/// The colours of friends and of marked places on the small map.
const FRIEND: [u8; 4] = [40, 190, 90, 255];
const MARKED: [u8; 4] = [255, 214, 40, 255];
/// The colour of where the player is asked to go: that of the marker that stands there.
const GOAL: [u8; 4] = [255, 110, 10, 255];
/// How far inside the rim the middle of the letter for north is, half as wide and half as high
/// as it is, and how thick its lines are, in the map's pixels.
const LETTER_IN_PX: f32 = 9.0;
const LETTER_PX: (f32, f32) = (3.5, 5.0);
const LETTER_LINE_PX: f32 = 2.4;
/// What is behind it.
const RIM_SHADE: [u8; 4] = [16, 18, 22, 255];

/// A small round map, drawn with the player's heading at the top.
pub struct Minimap {
    palette: Palette,
    side: u32,
    range_m: f64,
    pixels: Vec<u8>,
    image: Arc<[u8]>,
    revision: u64,
}

impl Default for Minimap {
    fn default() -> Self {
        Self::new(MAP_SIDE_PX, MAP_RANGE_M)
    }
}

impl Minimap {
    /// An empty map `side_px` pixels across that reaches `range_m` metres
    /// from its middle to its edge.
    pub fn new(side_px: u32, range_m: f64) -> Self {
        let side = side_px.clamp(16, Widget::MAX_IMAGE_SIDE_PX);
        let pixels = vec![0; (side * side * 4) as usize];
        Self {
            palette: Palette::USUAL,
            side,
            range_m: range_m.max(10.0),
            image: pixels.clone().into(),
            pixels,
            revision: 0,
        }
    }

    fn put(&mut self, x: i32, y: i32, color: [u8; 4]) {
        let side = self.side as i32;
        if x < 0 || y < 0 || x >= side || y >= side {
            return;
        }
        // Only inside the round face.
        let half = side as f32 * 0.5;
        let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
        if dx * dx + dy * dy > (half - 1.0) * (half - 1.0) {
            return;
        }
        let at = ((y * side + x) * 4) as usize;
        if let Some(pixel) = self.pixels.get_mut(at..at + 4) {
            pixel.copy_from_slice(&color);
        }
    }

    /// Draws a line `width` pixels wide between two points given in pixels.
    fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, color: [u8; 4]) {
        let reach = width * 0.5 + 0.5;
        let side = self.side as f32;
        let (x0, x1) = (a.0.min(b.0) - reach, a.0.max(b.0) + reach);
        let (y0, y1) = (a.1.min(b.1) - reach, a.1.max(b.1) + reach);
        if x1 < 0.0 || y1 < 0.0 || x0 > side || y0 > side {
            return;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length_squared = dx * dx + dy * dy;
        // How far along a row the line can reach from its middle there, with
        // a pixel to spare. A line that hardly climbs may fill the row.
        let across = |py: f32| {
            let reach_px = (width * 0.5 * length_squared.sqrt() / dy.abs()) + 1.0;
            let middle = a.0 + py * dx / dy;
            (middle - reach_px, middle + reach_px)
        };
        for y in y0.max(0.0) as i32..=y1.min(side - 1.0) as i32 {
            let (from, to) = if dy.abs() > 0.5 {
                let (from, to) = across(y as f32 + 0.5 - a.1);
                (x0.max(from), x1.min(to))
            } else {
                (x0, x1)
            };
            if to < 0.0 {
                continue;
            }
            for x in from.max(0.0) as i32..=to.min(side - 1.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let along = if length_squared > 0.0 {
                    ((px * dx + py * dy) / length_squared).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (ex, ey) = (px - dx * along, py - dy * along);
                if ex * ex + ey * ey <= width * width * 0.25 {
                    self.put(x, y, color);
                }
            }
        }
    }

    /// Everywhere that may be on the map when it is drawn around `center`,
    /// whichever way it is turned. Roads that lie wholly outside it need not
    /// be given to [`Minimap::draw`].
    pub fn reach(&self, center: Geodetic) -> GeoRect {
        GeoRect::around(center, self.range_m * 1.5)
    }

    /// Redraws the map around `center` with `heading_rad` at the top.
    ///
    /// `is_water` says whether a latitude and longitude, in radians, is
    /// open water; `marks` are other things to show, as places; `way` is
    /// a line to follow, drawn over the roads, with its end marked.
    pub fn draw<'a>(
        &mut self,
        center: Geodetic,
        heading_rad: f64,
        roads: impl Iterator<Item = &'a Road>,
        (marks, signs): (&[Geodetic], &[MapSign]),
        way: &[Geodetic],
        is_water: impl Fn(f64, f64) -> bool,
    ) {
        let palette = self.palette;
        let side = self.side as i32;
        let half = self.side as f64 * 0.5;
        let scale = half / self.range_m;
        let (sin, cos) = heading_rad.sin_cos();
        let metres_per_lon = EARTH_RADIUS_M * center.latitude_rad.cos().max(0.01);
        // Pixel of a place: east and north in metres, turned so the heading
        // points up the picture.
        let pixel = |latitude_rad: f64, longitude_rad: f64| {
            let east = (longitude_rad - center.longitude_rad) * metres_per_lon;
            let north = (latitude_rad - center.latitude_rad) * EARTH_RADIUS_M;
            let right = east * cos - north * sin;
            let up = east * sin + north * cos;
            ((half + right * scale) as f32, (half - up * scale) as f32)
        };

        self.pixels.fill(0);
        // Land and water, from a coarse grid of the ground.
        const CELL: i32 = 8;
        for cell_y in 0..=(side / CELL) {
            for cell_x in 0..=(side / CELL) {
                let (px, py) = (
                    f64::from(cell_x * CELL + CELL / 2),
                    f64::from(cell_y * CELL + CELL / 2),
                );
                let right = (px - half) / scale;
                let up = (half - py) / scale;
                let east = right * cos + up * sin;
                let north = -right * sin + up * cos;
                let latitude = center.latitude_rad + north / EARTH_RADIUS_M;
                let longitude = center.longitude_rad + east / metres_per_lon;
                let color = if is_water(latitude, longitude) {
                    palette.water
                } else {
                    palette.land
                };
                for y in cell_y * CELL..(cell_y + 1) * CELL {
                    for x in cell_x * CELL..(cell_x + 1) * CELL {
                        self.put(x, y, color);
                    }
                }
            }
        }

        // Roads, the lesser ones first so main roads lie on top.
        let reach = self.reach(center);
        let mut near: Vec<&Road> = roads
            .filter(|road| {
                road.points.iter().any(|p| {
                    reach.contains(
                        p.point.latitude_deg.to_radians(),
                        p.point.longitude_deg.to_radians(),
                    )
                })
            })
            .collect();
        let rank = |kind: RoadKind| match kind {
            RoadKind::Path | RoadKind::Rail => 0,
            RoadKind::Service => 1,
            RoadKind::Residential | RoadKind::Runway => 2,
            RoadKind::Minor => 3,
            RoadKind::Major | RoadKind::Motorway => 4,
        };
        near.sort_by_key(|road| rank(road.kind));
        for road in near {
            let (color, least) = match rank(road.kind) {
                0 => (palette.path, 1.0),
                4 => (palette.main_road, 3.0),
                3 => (palette.road, 2.2),
                _ => (palette.road, 1.5),
            };
            let width = (f64::from(road.width_m) * scale).max(least) as f32;
            for pair in road.points.windows(2) {
                let a = pixel(
                    pair[0].point.latitude_deg.to_radians(),
                    pair[0].point.longitude_deg.to_radians(),
                );
                let b = pixel(
                    pair[1].point.latitude_deg.to_radians(),
                    pair[1].point.longitude_deg.to_radians(),
                );
                self.line(a, b, width, color);
            }
        }

        // The way to follow, and a ring where it ends.
        for pair in way.windows(2) {
            let a = pixel(pair[0].latitude_rad, pair[0].longitude_rad);
            let b = pixel(pair[1].latitude_rad, pair[1].longitude_rad);
            self.line(a, b, 2.6, palette.way);
        }
        if let Some(end) = way.last() {
            let (x, y) = pixel(end.latitude_rad, end.longitude_rad);
            for step in 0..24 {
                let angle = step as f32 / 24.0 * std::f32::consts::TAU;
                self.put(
                    (x + angle.cos() * 5.0) as i32,
                    (y + angle.sin() * 5.0) as i32,
                    palette.way,
                );
            }
        }

        // Other things of note: a red square each.
        for mark in marks {
            let (x, y) = pixel(mark.latitude_rad, mark.longitude_rad);
            for dy in -3..=3 {
                for dx in -3..=3 {
                    let edge = dx == -3 || dx == 3 || dy == -3 || dy == 3;
                    self.put(
                        x as i32 + dx,
                        y as i32 + dy,
                        if edge { PLAYER } else { palette.mark },
                    );
                }
            }
        }

        // The player: an arrow pointing up, in the middle.
        let c = half as f32;
        self.line((c, c - 7.0), (c - 5.0, c + 6.0), 2.4, PLAYER);
        self.line((c, c - 7.0), (c + 5.0, c + 6.0), 2.4, PLAYER);
        self.line((c - 5.0, c + 6.0), (c, c + 2.5), 2.4, PLAYER);
        self.line((c + 5.0, c + 6.0), (c, c + 2.5), 2.4, PLAYER);

        // A rim, with a letter where north is.
        let rim = half as f32 - 2.0;
        let steps = (self.side * 4) as i32;
        for step in 0..steps {
            let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
            self.put(
                (c + angle.cos() * rim) as i32,
                (c + angle.sin() * rim) as i32,
                RIM,
            );
        }
        let north = (-(sin as f32), -(cos as f32));
        let (x, y) = (
            c + north.0 * (rim - LETTER_IN_PX),
            c + north.1 * (rim - LETTER_IN_PX),
        );
        let (wide, high) = LETTER_PX;
        // Dark round it, to be read over a bright road.
        for (width, color) in [
            (LETTER_LINE_PX + 3.0, RIM_SHADE),
            (LETTER_LINE_PX, palette.north),
        ] {
            self.line((x - wide, y + high), (x - wide, y - high), width, color);
            self.line((x - wide, y - high), (x + wide, y + high), width, color);
            self.line((x + wide, y + high), (x + wide, y - high), width, color);
        }

        for sign in signs {
            let (x, y) = pixel(sign.at.latitude_rad, sign.at.longitude_rad);
            let (x, y) = (x - c, y - c);
            let share = ((c - SIGN_RIM_PX) / x.hypot(y).max(1.0)).min(1.0);
            let (x, y) = ((c + x * share) as i32, (c + y * share) as i32);
            for dy in -SIGN_REACH_PX..=SIGN_REACH_PX {
                for dx in -SIGN_REACH_PX..=SIGN_REACH_PX {
                    let (color, out) = match sign.shape {
                        MapShape::Friend => (FRIEND, (dx as f32).hypot(dy as f32).round() as i32),
                        MapShape::Mark => (MARKED, dx.abs() + dy.abs()),
                        MapShape::Goal => {
                            let out = (dx as f32).hypot(dy as f32).round() as i32;
                            (if out < 2 { RIM } else { GOAL }, out)
                        }
                    };
                    if out <= SIGN_REACH_PX {
                        let edge = out == SIGN_REACH_PX;
                        self.put(x + dx, y + dy, if edge { RIM } else { color });
                    }
                }
            }
        }

        self.image = self.pixels.clone().into();
        self.revision += 1;
    }

    /// The map as a widget.
    pub fn widget(&self) -> Widget {
        Widget::Image {
            width_px: self.side,
            height_px: self.side,
            revision: self.revision,
            rgba: Arc::clone(&self.image),
        }
    }

    /// The colour of one pixel, for tests.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * self.side + x) * 4) as usize;
        self.pixels
            .get(at..at + 4)
            .and_then(|pixel| pixel.try_into().ok())
            .unwrap_or([0; 4])
    }

    /// The side of the map in pixels.
    pub fn side_px(&self) -> u32 {
        self.side
    }
}

/// The interface shown while playing.
#[derive(Default)]
pub struct Hud {
    map: Minimap,
    frames: u32,
    /// Whether there is no room for everything at once, or the bottom right
    /// corner is taken by a touch screen's buttons.
    crowded: bool,
    /// Whether another moment than the present is drawn, or the map instead of the world.
    past: bool,
    /// How much smaller than usual the interface is drawn, as a share taken off it.
    smaller: f32,
}

impl Hud {
    /// The clock and the weather, for the top right under the money: the
    /// local solar time at a longitude in degrees east, the kind of
    /// weather and the temperature in degrees Celsius, such as
    /// "14:05  rain, 14 C". The degree sign is left out: the text ports'
    /// fonts need not have it.
    pub fn sky_line(status: &PlayerStatus, longitude_deg: f64) -> PlacedWidget {
        let hour = Self::hour(status, longitude_deg);
        let minutes = (hour * 60.0).floor() as u32;
        PlacedWidget {
            anchor: Anchor::TopRight,
            offset_px: [-MARGIN_PX, MARGIN_PX + TEXT_PX + 10.0],
            widget: Widget::Text {
                text: format!(
                    "{:02}:{:02}  {}, {:.0} C",
                    minutes / 60 % 24,
                    minutes % 60,
                    status.weather.kind.words(),
                    status.weather.temperature_c
                ),
                size_px: TEXT_PX - 2.0,
                color: SOFT,
            },
        }
    }

    /// The hour of the day by the sun at a longitude in degrees, 0 to 24.
    pub fn hour(status: &PlayerStatus, longitude_deg: f64) -> f64 {
        local_hours(status.world_seconds, longitude_deg).rem_euclid(24.0)
    }

    /// Lines for what a player who cannot hear it would have heard, such as
    /// "[a car horn, to the left]", under the time of day.
    pub fn captions(lines: &[String]) -> Vec<PlacedWidget> {
        let first_px = MARGIN_PX + 2.0 * (TEXT_PX + 10.0) + 8.0;
        lines
            .iter()
            .enumerate()
            .map(|(below, line)| PlacedWidget {
                anchor: Anchor::TopRight,
                offset_px: [-MARGIN_PX, first_px + below as f32 * (TEXT_PX + 6.0)],
                widget: Widget::Text {
                    text: line.clone(),
                    size_px: TEXT_PX,
                    color: WHITE,
                },
            })
            .collect()
    }

    /// An interface that has drawn nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// True on the frames when the map should be redrawn: the first, and
    /// then a few times a second.
    pub fn map_is_due(&mut self) -> bool {
        let due = self.frames.is_multiple_of(MAP_REDRAW_FRAMES);
        self.frames = self.frames.wrapping_add(1);
        due
    }

    /// Fits the small map to an interface drawn at a share of its usual size: it shrinks
    /// by the square of that, for a prompt beside it needs more of a small window's width,
    /// and never grows. `most_px` is how long its sides are at most, in logical pixels.
    pub fn fit(&mut self, scale: f32, most_px: u32) {
        let side = (MAP_SIDE_PX as f32 * scale.clamp(0.1, 1.0).powi(2)).round() as u32;
        let side = side.min(most_px);
        self.smaller = 1.0 - scale.clamp(0.1, 1.0);
        if side != self.map.side {
            let revision = self.map.revision.wrapping_add(1);
            self.map = Minimap {
                revision,
                palette: self.map.palette,
                ..Minimap::new(side, MAP_RANGE_M)
            };
            // To be drawn at once.
            self.frames = 0;
        }
    }

    /// Draws the small map in colours that nobody confuses, or in the usual ones.
    pub fn set_easy_colors(&mut self, easy: bool) {
        let palette = if easy { Palette::EASY } else { Palette::USUAL };
        if self.map.palette != palette {
            self.map.palette = palette;
            // To be drawn at once.
            self.frames = 0;
        }
    }

    /// Turns what is on the screen round, left to right, as it is laid out for whoever
    /// reads from the right or has a touch screen's buttons at the left. `enlarged` is as
    /// in [`ow_port_ui::UiFrame::enlarged`].
    pub fn mirror(widgets: &mut [PlacedWidget], enlarged: f32) {
        for placed in widgets {
            let from_middle = matches!(
                placed.anchor,
                Anchor::TopCenter | Anchor::Center | Anchor::BottomCenter
            );
            placed.anchor = match placed.anchor {
                Anchor::TopLeft => Anchor::TopRight,
                Anchor::TopRight => Anchor::TopLeft,
                Anchor::BottomLeft => Anchor::BottomRight,
                Anchor::BottomRight => Anchor::BottomLeft,
                middle => middle,
            };
            // From the sides it is the near edge that is told, and from the middle the left.
            let wide_px = match &placed.widget {
                _ if !from_middle => 0.0,
                Widget::Text { text, size_px, .. } => block_width_px(text, *size_px),
                Widget::Progress { .. } => BAR_WIDE_PX * (1.0 + enlarged),
                Widget::Image { width_px, .. } => *width_px as f32,
                Widget::Button { .. } => 0.0,
            };
            placed.offset_px[0] = -placed.offset_px[0] - wide_px;
        }
    }

    /// Moves what the player is told to the left where it would reach the money and the time of
    /// day, and breaks the lines of the task, at the top left of a window `wide_px` logical pixels
    /// wide, between their words where they would reach the money and the time of day. What
    /// is under them moves down, but for an open list: that stays, and the task is cut to
    /// what there is room for over it. Lines beside the `buttons` at the top of a touch screen
    /// end before them. `scale` is how much larger than usual it is drawn. The buttons are as
    /// they are for the right hand.
    pub fn fit_task(
        &self,
        widgets: &mut Vec<PlacedWidget>,
        wide_px: f32,
        scale: f32,
        list_lines: usize,
        buttons: &[[f32; 4]],
    ) {
        let list_open = list_lines > 0;
        let list_px = scale * panel_top_px(self.crowded, list_lines);
        let corner_px = widgets
            .iter()
            .filter(|placed| {
                placed.anchor == Anchor::TopRight && placed.offset_px[1] < TOP_LINES_PX * scale
            })
            .filter_map(|placed| match &placed.widget {
                Widget::Text { text, size_px, .. } => {
                    Some(text_width_px(text, *size_px) - placed.offset_px[0])
                }
                _ => None,
            })
            .fold(0.0, f32::max);
        let mut down_px = 0.0;
        let mut fitted = Vec::with_capacity(widgets.len());
        for mut placed in std::mem::take(widgets) {
            let [x, y] = placed.offset_px;
            // What the player is told keeps clear of the time of day as well.
            if placed.anchor == Anchor::TopCenter
                && y < TOP_LINES_PX * scale
                && let Widget::Text { text, size_px, .. } = &placed.widget
            {
                let ends_px = wide_px * 0.5 - corner_px - BESIDE_MAP_PX;
                let most_px = (ends_px - text_width_px(text, *size_px))
                    .max(MARGIN_PX * scale - wide_px * 0.5);
                placed.offset_px[0] = x.min(most_px);
            }
            if placed.anchor != Anchor::TopLeft || (list_open && y >= list_px) {
                fitted.push(placed);
                continue;
            }
            placed.offset_px[1] += down_px;
            let task = match &placed.widget {
                Widget::Text {
                    text,
                    size_px,
                    color,
                } if y < TASK_ENDS_PX * scale => Some((text.clone(), *size_px, *color)),
                _ => None,
            };
            let Some((text, size_px, color)) = task else {
                // The bar of a task that left no room for it.
                if !(list_open && placed.offset_px[1] + size_of_bar_px(scale) > list_px) {
                    fitted.push(placed);
                }
                continue;
            };
            let room_px = (wide_px - corner_px - BESIDE_MAP_PX - x).max(LEAST_ROOM_PX);
            let line_px = size_px * LINE_SHARE;
            let top_px = placed.offset_px[1];
            // How long the line may be that is so many under the first.
            let room_at = |below: usize| {
                let from_px = top_px + line_px * below as f32;
                buttons
                    .iter()
                    .filter(|[_, top, _, bottom]| *top < from_px + line_px && *bottom > from_px)
                    .map(|[left, ..]| left - BESIDE_MAP_PX - x)
                    .fold(room_px, f32::min)
                    .max(LEAST_ROOM_PX)
            };
            let mut lines = if text_width_px(&text, size_px) <= room_at(0) {
                vec![text]
            } else {
                broken_by(&text, room_at, size_px)
            };
            if list_open {
                let most = ((list_px - top_px) / line_px).max(1.0) as usize;
                if lines.len() > most {
                    lines.truncate(most);
                    if let Some(last) = lines.last_mut() {
                        *last = cut_to(last, room_at(most - 1), size_px);
                    }
                }
            }
            down_px += line_px * lines.len().saturating_sub(1) as f32;
            fitted.extend(
                lines
                    .into_iter()
                    .enumerate()
                    .map(|(below, text)| PlacedWidget {
                        anchor: Anchor::TopLeft,
                        offset_px: [x, top_px + line_px * below as f32],
                        widget: Widget::Text {
                            text,
                            size_px,
                            color,
                        },
                    }),
            );
        }
        *widgets = fitted;
    }

    /// Lifts what is anchored to the bottom of a window clear of credits that reach
    /// `credits_px` up it, for an interface drawn at `scale` of its usual size.
    pub fn clear_credits(widgets: &mut [PlacedWidget], credits_px: f32, scale: f32) {
        let lift_px = (credits_px - VOICE_ABOVE_PX * scale).max(0.0);
        for placed in widgets {
            if matches!(
                placed.anchor,
                Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight
            ) {
                placed.offset_px[1] -= lift_px;
            }
        }
    }

    /// Breaks the words in the lower middle of a window `wide_px` logical pixels wide, which
    /// has no small map, where they are wider than it, and keeps them clear of credits that
    /// reach `credits_px` up it. What is told at the top and would begin outside the window is
    /// written smaller, as it stands on a line of its own.
    pub fn break_words(widgets: &mut [PlacedWidget], wide_px: f32, credits_px: f32) {
        let room_px = (wide_px - 2.0 * MARGIN_PX).max(LEAST_ROOM_PX);
        for placed in widgets {
            if placed.anchor == Anchor::BottomCenter
                && let Widget::Text { text, size_px, .. } = &mut placed.widget
            {
                let lines: Vec<String> = text
                    .lines()
                    .flat_map(|line| broken_to(line, room_px, *size_px))
                    .collect();
                let widest_px = lines
                    .iter()
                    .map(|line| text_width_px(line, *size_px))
                    .fold(0.0, f32::max);
                let up_px = placed.offset_px[1].min(-credits_px - BESIDE_MAP_PX);
                placed.offset_px = [-0.5 * widest_px, up_px];
                *text = lines.join("\n");
            } else if placed.anchor == Anchor::TopCenter
                && let Widget::Text { text, size_px, .. } = &mut placed.widget
            {
                let begins_px = wide_px * 0.5 + placed.offset_px[0];
                let long_px = block_width_px(text, *size_px);
                let room_px = begins_px + long_px - MARGIN_PX;
                if begins_px < MARGIN_PX && room_px > 0.0 && long_px > room_px {
                    *size_px *= room_px / long_px;
                    placed.offset_px[0] = MARGIN_PX - wide_px * 0.5;
                }
            }
        }
    }

    /// Writes what is at one side of a window `wide_px` by `high_px` logical pixels smaller where it
    /// would reach over the other edge. The lines of a list are as far apart as ever, so one
    /// may not be broken in two, and each is pointed at where it was. What is said in the very
    /// middle, such as how the line to the server does, is broken between its words instead,
    /// stands as far from one edge as from the other, and keeps clear of the small map where
    /// there is room beside it, and of an open list. Its lines go up from where it was, away from what is offered
    /// over the bars.
    pub fn fit_lines(widgets: &mut [PlacedWidget], (wide_px, high_px): (f32, f32)) {
        let map_px = map_corner_px(widgets).map_or(0.0, |[right_px, _]| right_px);
        let beside_px = wide_px - 2.0 * (map_px + BESIDE_MAP_PX);
        let list_ends_px = lines_end_px(widgets, high_px);
        for placed in widgets {
            if placed.anchor == Anchor::Center
                && let Widget::Text { text, size_px, .. } = &mut placed.widget
            {
                // Beside an open list, in what room it leaves. Where the map is at the left no list
                // is open, and only the speed stands over it.
                let beside_list_px = wide_px - list_ends_px - BESIDE_MAP_PX - MARGIN_PX;
                let middle_px = 0.5 * wide_px - 0.5 * block_width_px(text, *size_px);
                let is_over_list = map_px == 0.0
                    && list_ends_px > 0.0
                    && middle_px < list_ends_px + BESIDE_MAP_PX
                    && beside_list_px >= LEAST_BESIDE_PX;
                let room_px = if is_over_list {
                    beside_list_px
                } else if beside_px < LEAST_ROOM_PX {
                    wide_px - 2.0 * MARGIN_PX
                } else {
                    beside_px
                };
                let lines: Vec<String> = (text.lines())
                    .map(|line| {
                        if text_width_px(line, *size_px) <= room_px {
                            line.to_owned()
                        } else {
                            broken_to(line, room_px, *size_px).join("\n")
                        }
                    })
                    .collect();
                *text = lines.join("\n");
                let above = text.lines().count().saturating_sub(1).min(NOTICE_LINES_UP);
                let long_px = block_width_px(text, *size_px);
                placed.offset_px[0] = if is_over_list {
                    (list_ends_px + BESIDE_MAP_PX - 0.5 * wide_px).max(-0.5 * long_px)
                } else {
                    -0.5 * long_px
                };
                placed.offset_px[1] -= *size_px * LINE_SHARE * above as f32;
                continue;
            }
            let room_px = wide_px - placed.offset_px[0].abs() - MARGIN_PX;
            if matches!(placed.anchor, Anchor::TopLeft | Anchor::TopRight)
                && let Widget::Text { text, size_px, .. } = &mut placed.widget
            {
                let share = room_px / text_width_px(text, *size_px).max(1.0);
                *size_px *= share.clamp(LEAST_SHRUNK, 1.0);
            }
        }
    }

    /// Breaks the lines in the lower middle of a window `wide_px` by `high_px` logical pixels
    /// that are wider than there is room for beside the small map, or in the window, between
    /// their words. Those above are lifted by as much.
    pub fn break_lines(widgets: &mut Vec<PlacedWidget>, (wide_px, high_px): (f32, f32)) {
        let map = map_corner_px(widgets);
        let (mut lines, others): (Vec<_>, Vec<_>) =
            std::mem::take(widgets).into_iter().partition(|placed| {
                placed.anchor == Anchor::BottomCenter
                    && matches!(placed.widget, Widget::Text { .. })
            });
        *widgets = others;
        // From the lowest up.
        lines.sort_by(|a, b| b.offset_px[1].total_cmp(&a.offset_px[1]));
        let mut lift_px = 0.0;
        for mut placed in lines {
            placed.offset_px[1] -= lift_px;
            let Widget::Text {
                text,
                size_px,
                color,
            } = &placed.widget
            else {
                continue;
            };
            let (size_px, color) = (*size_px, *color);
            let line_px = size_px * LINE_SHARE;
            let top_px = high_px + placed.offset_px[1] - line_px;
            let taken_px = map
                .filter(|map| top_px < map[1])
                .map_or(0.0, |[right_px, _]| right_px);
            // In a usual window the map is in the other corner. A line that is broken reaches
            // further up, where something else may stand.
            let bottom_px = placed.offset_px[1];
            let room_of = |lines: usize| {
                let low_px = low_right_px(widgets, bottom_px - line_px * lines as f32, bottom_px);
                wide_px - 2.0 * (taken_px.max(low_px) + BESIDE_MAP_PX)
            };
            let room_px = room_of(1);
            let fits = text_width_px(text, size_px) <= room_px;
            if fits || room_px < LEAST_ROOM_PX {
                widgets.push(placed);
                continue;
            }
            let once = broken_to(text, room_px, size_px);
            let broken = match room_of(once.len()) {
                less_px if less_px < room_px && less_px >= LEAST_ROOM_PX => {
                    broken_to(text, less_px, size_px)
                }
                _ => once,
            };
            lift_px += line_px * broken.len().saturating_sub(1) as f32;
            for (above, text) in broken.into_iter().rev().enumerate() {
                widgets.push(PlacedWidget {
                    anchor: placed.anchor,
                    offset_px: [
                        -0.5 * text_width_px(&text, size_px),
                        placed.offset_px[1] - line_px * above as f32,
                    ],
                    widget: Widget::Text {
                        text,
                        size_px,
                        color,
                    },
                });
            }
        }
    }

    /// Has what is in the lower middle of a window `wide_px` by `high_px` logical pixels keep
    /// clear of a touch screen's buttons, of the small map and of what is at its sides: beside
    /// them where there is room, and above them otherwise. Where there is none at all, as on a
    /// small phone held upright, the words are written smaller. The buttons are as they are for
    /// the right hand.
    pub fn clear_buttons(
        widgets: &mut Vec<PlacedWidget>,
        buttons: &[[f32; 4]],
        window_px: (f32, f32),
        scale: f32,
    ) {
        // Last in shorter lines too, as beside a button at the edge.
        let mut last = None;
        for (shorter, smaller) in (SMALLER.map(|smaller| (1.0, smaller)).into_iter()).chain(
            SMALLER
                .map(|smaller| (smaller, smaller))
                .into_iter()
                .skip(1),
        ) {
            let mut tried = widgets.clone();
            if Self::lay_beside(&mut tried, buttons, window_px, (scale, smaller, shorter)) {
                *widgets = tried;
                return;
            }
            if shorter >= 1.0 {
                last = Some(tried);
            }
        }
        if let Some(tried) = last {
            *widgets = tried;
        }
    }

    /// Lays what is in the lower middle as [`Hud::clear_buttons`] says, with its words at a
    /// share of their size and in lines that may be a share as long, and says whether there was
    /// room for all of it.
    fn lay_beside(
        widgets: &mut Vec<PlacedWidget>,
        buttons: &[[f32; 4]],
        (wide_px, high_px): (f32, f32),
        (scale, smaller, shorter): (f32, f32, f32),
    ) -> bool {
        let (mut lower, others): (Vec<_>, Vec<_>) = std::mem::take(widgets)
            .into_iter()
            .partition(|placed| placed.anchor == Anchor::BottomCenter);
        *widgets = others;
        let map = widgets
            .iter()
            .find_map(|placed| match (placed.anchor, &placed.widget) {
                (
                    Anchor::TopLeft,
                    Widget::Image {
                        width_px,
                        height_px,
                        ..
                    },
                ) => Some((
                    placed.offset_px[0] + *width_px as f32,
                    placed.offset_px[1] + *height_px as f32,
                )),
                _ => None,
            });
        // The words at either side, such as what the radio plays and how fast a vehicle goes.
        let words: Vec<(Anchor, [f32; 4])> = widgets
            .iter()
            .filter_map(|placed| {
                let Widget::Text { text, size_px, .. } = &placed.widget else {
                    return None;
                };
                let [x, y] = placed.offset_px;
                let long_px = block_width_px(text, *size_px);
                let ends_px = y + size_px * LINE_SHARE * text.lines().count().max(1) as f32;
                match placed.anchor {
                    Anchor::TopLeft => Some((placed.anchor, [x, y, x + long_px, ends_px])),
                    Anchor::TopRight => {
                        let right_px = wide_px + x;
                        Some((placed.anchor, [right_px - long_px, y, right_px, ends_px]))
                    }
                    _ => None,
                }
            })
            .collect();
        // From where to where across the window nothing is between two heights.
        let room = |top_px: f32, bottom_px: f32| {
            let beside = |side: Anchor| {
                words.iter().filter_map(move |(anchor, span)| {
                    (*anchor == side && span[1] < bottom_px && span[3] > top_px).then_some(span)
                })
            };
            let from_px = map
                .filter(|(_, ends_px)| top_px < *ends_px)
                .map_or(MARGIN_PX, |(right_px, _)| right_px + BESIDE_MAP_PX);
            let from_px = beside(Anchor::TopLeft)
                .map(|[_, _, right, _]| right + BESIDE_MAP_PX)
                .fold(from_px, f32::max);
            let to_px = buttons
                .iter()
                .chain(beside(Anchor::TopRight))
                .filter(|[_, top, _, bottom]| *top < bottom_px && *bottom > top_px)
                .map(|[left, ..]| left - BESIDE_MAP_PX)
                .fold(wide_px - MARGIN_PX, f32::min);
            (from_px, to_px)
        };
        // In a narrow window the words make do with what there is beside the map.
        let least_px = map
            .map_or(LEAST_BESIDE_PX, |(right_px, _)| {
                (wide_px - right_px - BESIDE_MAP_PX - MARGIN_PX) * shorter
            })
            .clamp(LEAST_ROOM_PX, LEAST_BESIDE_PX);
        let highest_px = map.map_or(high_px * 0.5, |_| HIGH_MAP_TOP_PX.min(high_px * 0.5));
        let mut all_fit = true;
        let mut last_px: Option<f32> = None;
        // As near the middle as there is room for.
        let begins = |(from_px, to_px): (f32, f32), long_px: f32| {
            ((wide_px - long_px) * 0.5)
                .min(to_px - long_px)
                .max(from_px)
                .min((wide_px - long_px - BESIDE_MAP_PX).max(0.0))
        };
        // From the lowest up, and the two bars, which are side by side, as one.
        lower.sort_by(|a, b| b.offset_px[1].total_cmp(&a.offset_px[1]));
        if smaller < RUN_TOGETHER_BELOW {
            lower = run_together(lower);
        }
        let mut lift_px = 0.0;
        let mut bars: Option<f32> = None;
        for mut placed in lower {
            if matches!(placed.widget, Widget::Progress { .. }) {
                let long_px = BARS_WIDE_PX * scale;
                let left_px = *bars.get_or_insert_with(|| {
                    let mut at_px = high_px + placed.offset_px[1] - lift_px;
                    let tall_px = size_of_bar_px(scale);
                    // The bar itself is under the words.
                    let fits = |at_px: f32| {
                        let (from_px, to_px) = room(at_px - tall_px, at_px + tall_px * 0.5);
                        to_px - from_px >= long_px
                    };
                    while !fits(at_px) && at_px > high_px * 0.5 {
                        at_px -= STEP_UP_PX;
                        lift_px += STEP_UP_PX;
                    }
                    begins(room(at_px - tall_px, at_px + tall_px * 0.5), long_px)
                });
                placed.offset_px[0] += left_px - (wide_px - long_px) * 0.5;
                placed.offset_px[1] -= lift_px;
                widgets.push(placed);
                continue;
            }
            placed.offset_px[1] -= lift_px;
            // Smaller words need less room over the bars.
            if smaller < 1.0 && bars.is_some() {
                placed.offset_px[1] += CLOSER_PX;
            }
            let Widget::Text {
                text,
                size_px,
                color,
            } = placed.widget
            else {
                widgets.push(placed);
                continue;
            };
            let size_px = size_px * smaller;
            let line_px = size_px * LINE_SHARE;
            // What is run together leaves a gap, which the next closes.
            if let Some(ends_px) = last_px.filter(|_| smaller < RUN_TOGETHER_BELOW) {
                placed.offset_px[1] = ends_px;
            }
            let mut left = text;
            // The last words are the lowest, so that a line more moves only what is above.
            while !left.is_empty() {
                let mut at_px = high_px + placed.offset_px[1];
                let wanted_px = text_width_px(&left, size_px).min(least_px);
                let span = loop {
                    let span = room(at_px - line_px, at_px);
                    if span.1 - span.0 >= wanted_px {
                        break span;
                    }
                    if at_px - line_px - WORDS_UP_PX < highest_px {
                        all_fit = false;
                        break span;
                    }
                    at_px -= WORDS_UP_PX;
                    lift_px += WORDS_UP_PX;
                    placed.offset_px[1] -= WORDS_UP_PX;
                };
                let room_px = (span.1 - span.0).max(LEAST_ROOM_PX);
                let mut parts = broken_to(&left, room_px, size_px);
                let Some(line) = parts.pop() else {
                    break;
                };
                left = parts.join(" ");
                let long_px = text_width_px(&line, size_px);
                widgets.push(PlacedWidget {
                    anchor: Anchor::BottomCenter,
                    offset_px: [begins(span, long_px) - wide_px * 0.5, placed.offset_px[1]],
                    widget: Widget::Text {
                        text: line,
                        size_px,
                        color,
                    },
                });
                if !left.is_empty() {
                    placed.offset_px[1] -= line_px;
                    lift_px += line_px;
                }
            }
            last_px = Some(placed.offset_px[1] - line_px);
        }
        all_fit
    }

    /// Has the lines at the left keep clear of the buttons at the top of a touch screen, which on
    /// a phone held upright reach nearly to the small map. How fast a vehicle goes, over the map,
    /// is written a little smaller, or stands under the map. What is told of something looked
    /// at goes under the buttons, and the heading of a list, if one is open, ends before the one
    /// that closes it. The buttons are as they are for the right hand.
    pub fn clear_left(widgets: &mut [PlacedWidget], buttons: &[[f32; 4]], list_open: bool) {
        let map = widgets
            .iter()
            .find_map(|placed| match (placed.anchor, &placed.widget) {
                (Anchor::TopLeft, Widget::Image { height_px, .. }) => {
                    let top_px = placed.offset_px[1];
                    Some((top_px, top_px + *height_px as f32))
                }
                _ => None,
            });
        // Under which the lines go that several buttons lie over.
        let mut under: Option<f32> = None;
        for placed in widgets {
            let Widget::Text { text, size_px, .. } = &mut placed.widget else {
                continue;
            };
            if placed.anchor != Anchor::TopLeft {
                continue;
            }
            let [x, y] = &mut placed.offset_px;
            if let Some(down_px) = under {
                *y += down_px;
                continue;
            }
            let long_px = text_width_px(text, *size_px);
            let line_px = *size_px * LINE_SHARE;
            let (right_px, bottom_px) = (*x + long_px, *y + line_px);
            // Of an open list a button that only touches the top of a line leaves it as it is.
            let touched_px = if list_open { *y + line_px * 0.6 } else { *y };
            let met = (buttons.iter()).filter(|[left, top, _, bottom]| {
                *left < right_px && *top < bottom_px && *bottom > touched_px
            });
            let Some(left_px) = met.map(|[left, ..]| *left).reduce(f32::min) else {
                continue;
            };
            let share = (left_px - BESIDE_MAP_PX - *x) / long_px.max(1.0);
            // The lines of an open list stay where they are tapped, beside the button to close it.
            if share >= LEAST_BESIDE_BUTTONS || list_open {
                *size_px *= share.max(LEAST_SHRUNK);
                continue;
            }
            match map {
                // Only the line over the map, not a task above it.
                Some((top_px, ends_px)) => {
                    if *y > top_px - 2.0 * SPEED_OVER_MAP_PX && *y < top_px {
                        *y = ends_px + BESIDE_MAP_PX * 0.5;
                        // There it ends before the buttons of the lower right, and a smaller
                        // line meets fewer.
                        let low_px = line_px * LEAST_BESIDE_BUTTONS * LEAST_BESIDE_BUTTONS;
                        let before_px = (buttons.iter())
                            .filter(|[_, top, _, bottom]| *top < *y + low_px && *bottom > *y)
                            .map(|[left, ..]| left - BESIDE_MAP_PX - *x)
                            .fold(long_px, f32::min);
                        *size_px *= (before_px / long_px.max(1.0)).clamp(LEAST_SHRUNK, 1.0);
                    }
                }
                None => {
                    let rows_end_px = (buttons.iter())
                        .filter(|[left, top, ..]| {
                            *left < right_px && *top < bottom_px + PANEL_TOP_PX
                        })
                        .map(|[.., bottom]| *bottom)
                        .fold(*y, f32::max);
                    let down_px = rows_end_px + BESIDE_MAP_PX - *y;
                    *y += down_px;
                    under = Some(down_px);
                }
            }
        }
    }

    /// Makes room at the top of a phone's window `wide_px` logical pixels wide. What is told
    /// beside a task goes over what is offered, in the lower middle. In one held upright the
    /// time of day goes without the weather while there is a task, something is told or a list
    /// is open, and a task is written smaller.
    pub fn fit_phone(widgets: &mut [PlacedWidget], wide_px: f32, list_open: bool) {
        if wide_px >= PHONE_PX {
            return;
        }
        let is_upright = wide_px < UPRIGHT_PX;
        let is_task = |placed: &PlacedWidget| {
            placed.anchor == Anchor::TopLeft
                && placed.offset_px[1] < TASK_ENDS_PX
                && matches!(placed.widget, Widget::Text { .. })
        };
        let is_told = |placed: &PlacedWidget| {
            placed.anchor == Anchor::TopCenter && placed.offset_px[1] < TASK_ENDS_PX
        };
        if !list_open
            && !widgets
                .iter()
                .any(|placed| is_task(placed) || is_told(placed))
        {
            return;
        }
        let has_task = !list_open && widgets.iter().any(is_task);
        // A task of many lines is written smaller again.
        let room_px = wide_px - 2.0 * MARGIN_PX - BESIDE_MAP_PX - text_width_px("$250.00", TEXT_PX);
        let task_lines: f32 = widgets
            .iter()
            .filter(|placed| is_task(placed))
            .filter_map(|placed| match &placed.widget {
                Widget::Text { text, .. } => {
                    Some((text_width_px(text, TASK_UPRIGHT_PX) / room_px.max(1.0)).ceil())
                }
                _ => None,
            })
            .sum();
        let task_px = if task_lines > TASK_LINES_UPRIGHT {
            LONG_TASK_UPRIGHT_PX
        } else {
            TASK_UPRIGHT_PX
        };
        // There is one line for what is told at the top of a narrow window.
        let mut has_told = false;
        let mut over_px = widgets
            .iter()
            .filter(|placed| placed.anchor == Anchor::BottomCenter)
            .map(|placed| match placed.widget {
                // As far over the bars as what is offered usually is.
                Widget::Progress { .. } => placed.offset_px[1] - size_of_bar_px(1.0) - CLOSER_PX,
                _ => placed.offset_px[1],
            })
            .reduce(f32::min);
        for placed in widgets {
            let goes_down = is_told(placed)
                && (has_task
                    || (is_upright
                        && (has_told
                            || matches!(&placed.widget, Widget::Text { text, .. }
                                if text.chars().count() > TOLD_UPRIGHT_CHARS))));
            has_told |= is_told(placed);
            if goes_down
                && let Widget::Text { text, size_px, .. } = &placed.widget
                && let Some(over_px) = &mut over_px
            {
                *over_px -= TEXT_PX * LINE_SHARE;
                placed.anchor = Anchor::BottomCenter;
                placed.offset_px = [-0.5 * text_width_px(text, *size_px), *over_px];
                continue;
            }
            if !is_upright {
                // Of a phone that lies, a task that is not done in two lines reaches the buttons.
                if is_task(placed)
                    && let Widget::Text { text, size_px, .. } = &mut placed.widget
                    && text_width_px(text, *size_px) > 2.0 * (wide_px - CLOCK_ROOM_PX)
                {
                    *size_px = size_px.min(TASK_UPRIGHT_PX);
                }
                continue;
            }
            let is_task = is_task(placed);
            let is_right = placed.anchor == Anchor::TopRight && placed.offset_px[1] < TOP_LINES_PX;
            let Widget::Text { text, size_px, .. } = &mut placed.widget else {
                continue;
            };
            if is_task {
                *size_px = size_px.min(task_px);
            } else if is_right
                && let Some((time, _)) = text.split_once("  ")
                && time.contains(':')
            {
                *text = time.to_owned();
            }
        }
    }

    /// Has the lines at the right of a window `wide_px` logical pixels wide, such as what the
    /// radio plays, go under the buttons at the top of a touch screen they would lie behind, and
    /// end before those at the side. The buttons are as they are for the right hand.
    pub fn clear_top_buttons(widgets: &mut [PlacedWidget], buttons: &[[f32; 4]], wide_px: f32) {
        let map_px = map_corner_px(widgets).map_or(MARGIN_PX, |[right_px, _]| right_px);
        let met = |top_px: f32, bottom_px: f32, left_px: f32| {
            buttons.iter().filter(move |[_, top, right, bottom]| {
                *top < bottom_px && *bottom > top_px && *right > left_px
            })
        };
        // What is told, which a task may have sent down to the buttons, ends before them where
        // nothing at the left is in the way.
        let left: Vec<[f32; 3]> = (widgets.iter())
            .filter_map(|placed| match &placed.widget {
                Widget::Text { text, size_px, .. } if placed.anchor == Anchor::TopLeft => {
                    let [x, y] = placed.offset_px;
                    Some([
                        x + text_width_px(text, *size_px),
                        y,
                        y + size_px * LINE_SHARE,
                    ])
                }
                _ => None,
            })
            .collect();
        for placed in widgets.iter_mut() {
            let Widget::Text { text, size_px, .. } = &placed.widget else {
                continue;
            };
            if placed.anchor != Anchor::TopCenter {
                continue;
            }
            let long_px = block_width_px(text, *size_px);
            let [x, y] = placed.offset_px;
            let ends_px = y + size_px * LINE_SHARE * text.lines().count().max(1) as f32;
            let from_px = wide_px * 0.5 + x;
            let before_px = met(y, ends_px, from_px)
                .filter(|[left, ..]| *left < from_px + long_px)
                .map(|[left, ..]| left - BESIDE_MAP_PX - long_px)
                .reduce(f32::min);
            let free_px = (left.iter())
                .filter(|[_, top, bottom]| *top < ends_px && *bottom > y)
                .map(|[right, ..]| right + BESIDE_MAP_PX)
                .fold(MARGIN_PX, f32::max);
            if let Some(before_px) = before_px.filter(|before_px| *before_px >= free_px) {
                placed.offset_px[0] = before_px - wide_px * 0.5;
            }
        }
        let mut lines: Vec<&mut PlacedWidget> = (widgets.iter_mut())
            .filter(|placed| {
                placed.anchor == Anchor::TopRight && matches!(placed.widget, Widget::Text { .. })
            })
            .collect();
        lines.sort_by(|a, b| a.offset_px[1].total_cmp(&b.offset_px[1]));
        let mut free_from_px = 0.0_f32;
        for placed in lines {
            let Widget::Text { text, size_px, .. } = &mut placed.widget else {
                continue;
            };
            let line_px = *size_px * LINE_SHARE;
            let long_px = text_width_px(text, *size_px);
            let [x, y] = &mut placed.offset_px;
            *y = y.max(free_from_px);
            let left_px = wide_px + *x - long_px;
            // Under the row it meets, and under the next as well where that leaves no room.
            // Lower down the buttons are beside it, not above.
            let mut beside = None;
            while let Some(ends_px) = met(*y, *y + line_px, left_px)
                .map(|[_, _, _, bottom]| *bottom)
                .reduce(f32::min)
                .filter(|_| {
                    beside.is_none_or(|side_px| side_px - map_px - BESIDE_MAP_PX < LEAST_ROOM_PX)
                })
            {
                *y = ends_px + BESIDE_MAP_PX * 0.5;
                beside = Some(
                    met(*y, *y + line_px, left_px)
                        .map(|[left, ..]| left - BESIDE_MAP_PX)
                        .fold(wide_px - MARGIN_PX, f32::min),
                );
            }
            if let Some(side_px) = beside {
                let room_px = side_px - map_px - BESIDE_MAP_PX;
                // Which key it is goes first, for a button says so.
                if long_px > room_px
                    && let Some((played, _)) = text.split_once(KEY_TOLD)
                {
                    *text = played.to_owned();
                }
                let long_px = text_width_px(text, *size_px);
                if long_px > room_px && room_px >= LEAST_ROOM_PX {
                    *text = broken_to(text, room_px, *size_px).join("\n");
                }
                *x = side_px - wide_px;
                free_from_px = *y + line_px * text.lines().count().max(1) as f32;
            }
        }
    }

    /// Leaves out what would show through the board of letters on a touch screen: what is at
    /// the bottom and in its middle. Of what is told at the left, as of something looked at,
    /// the lines stay that end over the board, which begins `board_px` down the window, and the
    /// first at least.
    pub fn leave_to_board(widgets: &mut Vec<PlacedWidget>, board_px: f32) {
        let mut is_first = true;
        // Over a board that leaves room for a list what is typed stands between the two.
        let typed_px = if board_px > LOW_BOARD_PX {
            TEXT_PX * LINE_SHARE + BESIDE_MAP_PX
        } else {
            0.0
        };
        widgets.retain_mut(|placed| {
            let Widget::Text { size_px, .. } = &placed.widget else {
                return !matches!(placed.anchor, Anchor::BottomCenter | Anchor::BottomLeft);
            };
            match placed.anchor {
                Anchor::BottomCenter | Anchor::BottomLeft => false,
                Anchor::TopLeft => {
                    let highest_px = board_px - typed_px - size_px * LINE_SHARE;
                    let y = &mut placed.offset_px[1];
                    let stays = is_first || *y <= highest_px;
                    *y = y.min(highest_px);
                    is_first = false;
                    stays
                }
                Anchor::TopCenter if typed_px > 0.0 => {
                    placed.offset_px[1] = board_px - typed_px;
                    true
                }
                _ => true,
            }
        });
    }

    /// Breaks what was said, at the lower left of a window `wide_px` logical pixels wide, where
    /// it would reach over the bars of health and stamina. Those above are lifted by as much.
    pub fn clear_talk(widgets: &mut Vec<PlacedWidget>, wide_px: f32) {
        let bars_px = widgets
            .iter()
            .filter(|placed| {
                placed.anchor == Anchor::BottomCenter
                    && matches!(placed.widget, Widget::Progress { .. })
            })
            .map(|placed| 0.5 * wide_px + placed.offset_px[0])
            .reduce(f32::min);
        let Some(bars_px) = bars_px else {
            return;
        };
        let (mut talk, others): (Vec<_>, Vec<_>) =
            std::mem::take(widgets).into_iter().partition(|placed| {
                placed.anchor == Anchor::BottomLeft && matches!(placed.widget, Widget::Text { .. })
            });
        *widgets = others;
        // From the lowest up.
        talk.sort_by(|a, b| b.offset_px[1].total_cmp(&a.offset_px[1]));
        let mut lift_px = 0.0;
        for mut placed in talk {
            placed.offset_px[1] -= lift_px;
            let room_px = bars_px - BESIDE_MAP_PX - placed.offset_px[0];
            if let Widget::Text { text, size_px, .. } = &mut placed.widget
                && room_px >= LEAST_TALK_PX
                && text_width_px(text, *size_px) > room_px
            {
                let lines = broken_to(text, room_px, *size_px);
                lift_px += *size_px * LINE_SHARE * lines.len().saturating_sub(1) as f32;
                *text = lines.join("\n");
            }
            widgets.push(placed);
        }
    }

    /// Lifts the small map, with the speed over it, off the bars of health and stamina in a
    /// window `wide_px` logical pixels wide, where it stands in the bottom right corner of one
    /// so narrow that the bars reach under it: a phone held upright with a list open.
    pub fn clear_bars(widgets: &mut [PlacedWidget], wide_px: f32, text_scale: f32) {
        let bars = widgets
            .iter()
            .filter(|placed| {
                placed.anchor == Anchor::BottomCenter
                    && matches!(placed.widget, Widget::Progress { .. })
            })
            .map(|placed| {
                let [x, y] = placed.offset_px;
                let right_px = wide_px * 0.5 + x + BAR_WIDE_PX * text_scale;
                (right_px, y - size_of_bar_px(text_scale))
            })
            .reduce(|a, b| (a.0.max(b.0), a.1.min(b.1)));
        let map = widgets
            .iter()
            .find_map(|placed| match (placed.anchor, &placed.widget) {
                (Anchor::BottomRight, Widget::Image { width_px, .. }) => Some((
                    wide_px + placed.offset_px[0] - *width_px as f32,
                    placed.offset_px[1],
                )),
                _ => None,
            });
        let (Some((right_px, top_px)), Some((left_px, bottom_px))) = (bars, map) else {
            return;
        };
        let lift_px = bottom_px - (top_px - BESIDE_MAP_PX);
        if left_px >= right_px + BESIDE_MAP_PX || lift_px <= 0.0 {
            return;
        }
        for placed in widgets {
            if placed.anchor == Anchor::BottomRight && placed.offset_px[1] <= bottom_px {
                placed.offset_px[1] -= lift_px;
            }
        }
    }

    /// Moves what the player is told, at the top of a window `wide_px` logical pixels wide,
    /// left until it is clear of what is at the right, such as the time and the weather, and
    /// down until it lies over no text that begins at the left, such as a long task. What is
    /// at the right is moved down in the same way.
    pub fn clear_task(widgets: &mut [PlacedWidget], wide_px: f32) {
        let text_of = |placed: &PlacedWidget, anchor: Anchor| match &placed.widget {
            Widget::Text { text, size_px, .. } if placed.anchor == anchor => {
                Some((text_width_px(text, *size_px), size_px * LINE_SHARE))
            }
            _ => None,
        };
        let mut left: Vec<[f32; 3]> = widgets
            .iter()
            .filter_map(|placed| {
                let is_bar = placed.anchor == Anchor::TopLeft
                    && matches!(placed.widget, Widget::Progress { .. });
                // The bar of a task has its words over it.
                let bar = is_bar.then_some((BAR_WIDE_PX, size_of_bar_px(1.0)));
                let (width_px, line_px) = text_of(placed, Anchor::TopLeft).or(bar)?;
                let [x, y] = placed.offset_px;
                Some([x + width_px, y, y + line_px])
            })
            .collect();
        left.sort_by(|a, b| a[1].total_cmp(&b[1]));
        // What is at the right goes under a long line from the left, as the radio under the speed.
        for placed in widgets.iter_mut() {
            let Some((width_px, line_px)) = text_of(placed, Anchor::TopRight) else {
                continue;
            };
            let [x, y] = &mut placed.offset_px;
            for [right_px, top_px, bottom_px] in &left {
                let meets = wide_px + *x - width_px < right_px + BESIDE_MAP_PX;
                if meets && *y < *bottom_px && *y + line_px > *top_px {
                    *y = bottom_px + BESIDE_MAP_PX;
                }
            }
        }
        let right: Vec<[f32; 3]> = widgets
            .iter()
            .filter_map(|placed| {
                let (width_px, line_px) = text_of(placed, Anchor::TopRight)?;
                let [x, y] = placed.offset_px;
                Some([wide_px + x - width_px, y, y + line_px])
            })
            .collect();
        for placed in widgets {
            let Some((width_px, line_px)) = text_of(placed, Anchor::TopCenter) else {
                continue;
            };
            // Where what is at the right begins, on the line at `y`: the edge of the window where
            // nothing is.
            let ends_px = |y: f32| {
                right
                    .iter()
                    .filter(|[_, top_px, bottom_px]| y < *bottom_px && y + line_px > *top_px)
                    .map(|[left_px, ..]| left_px - BESIDE_MAP_PX)
                    .fold(wide_px - MARGIN_PX, f32::min)
            };
            let y = placed.offset_px[1];
            let mut width_px = width_px;
            if ends_px(y) - width_px < MARGIN_PX {
                // Too long for its own line in a narrow window: it goes where there is most room,
                // such as beside the money, and is written smaller there.
                let is_free = |y: f32| {
                    !left
                        .iter()
                        .any(|[_, top_px, bottom_px]| y < *bottom_px && y + line_px > *top_px)
                };
                let best = right
                    .iter()
                    .map(|[_, top_px, _]| *top_px)
                    .filter(|top_px| is_free(*top_px))
                    .fold(y, |best, top_px| {
                        if ends_px(top_px) > ends_px(best) {
                            top_px
                        } else {
                            best
                        }
                    });
                let share = ((ends_px(best) - MARGIN_PX) / width_px).clamp(LEAST_SHRUNK, 1.0);
                placed.offset_px = [f32::INFINITY, best];
                if let Widget::Text { text, size_px, .. } = &mut placed.widget {
                    if wide_px < UPRIGHT_PX && share < TOLD_UPRIGHT {
                        *size_px *= TOLD_UPRIGHT;
                        let room_px = ends_px(best) - MARGIN_PX;
                        *text = broken_to(text, room_px.max(LEAST_ROOM_PX), *size_px).join("\n");
                        width_px = block_width_px(text, *size_px);
                    } else {
                        *size_px *= share;
                        width_px *= share;
                    }
                }
            }
            let y = placed.offset_px[1];
            // Going under what is at the left may bring it beside something else at the right.
            let fits_px = |y: f32| (ends_px(y) - width_px).max(MARGIN_PX) - wide_px * 0.5;
            let usual_px = placed.offset_px[0];
            placed.offset_px[0] = usual_px.min(fits_px(y));
            let from_px = wide_px * 0.5 + placed.offset_px[0];
            for [right_px, top_px, bottom_px] in &left {
                let y = &mut placed.offset_px[1];
                if from_px < right_px + BESIDE_MAP_PX && *y < *bottom_px && *y + line_px > *top_px {
                    *y = bottom_px + BESIDE_MAP_PX;
                }
            }
            if placed.offset_px[1] > y {
                placed.offset_px[0] = usual_px.min(fits_px(placed.offset_px[1]));
            }
        }
    }

    /// Says whether the bottom right corner is taken, so that the small map
    /// and the speed go to the left side.
    pub fn set_crowded(&mut self, crowded: bool) {
        self.crowded = crowded;
    }

    /// Says whether another moment than the present is drawn, or the map over the whole screen:
    /// how fast and how well the player is now has nothing to do with it, nor has the small
    /// map, and they are left out.
    pub(crate) fn set_past(&mut self, past: bool) {
        self.past = past;
    }

    /// The map, to redraw when [`Hud::map_is_due`] says so.
    pub fn map_mut(&mut self) -> &mut Minimap {
        &mut self.map
    }

    /// The widgets for talk: the last things said, what the player is
    /// typing to say, with the letters they could change to, and a notice in the middle when the session has
    /// ended or the server said no. `turn` puts the words of the game in the player's language;
    /// what people type and say stays as it is.
    pub(crate) fn talk_widgets(
        lines: &[String],
        saying: Option<&str>,
        letters: Option<&str>,
        notice: &str,
        turn: &dyn Fn(&mut String),
    ) -> Vec<PlacedWidget> {
        let text = |anchor, offset_px, text: String, size_px| PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text,
                size_px,
                color: WHITE,
            },
        };
        let mut widgets = Vec::new();
        let mut y = -TALK_ABOVE_PX;
        if let Some(saying) = saying {
            // The end of it, which is where the player is.
            let from = saying.chars().count().saturating_sub(SAY_SHOWN);
            let end: String = saying.chars().skip(from).collect();
            let mut line = "Say: _".to_owned();
            turn(&mut line);
            widgets.push(Self::told(line.replacen('_', &format!("{end}_"), 1)));
            if let Some(letters) = letters {
                let mut line = format!("Left Alt: {letters}");
                turn(&mut line);
                widgets.push(text(
                    Anchor::BottomLeft,
                    [MARGIN_PX, y],
                    line,
                    TEXT_PX - 2.0,
                ));
                y -= TEXT_PX + 2.0;
            }
        }
        for line in lines.iter().rev().take(TALK_LINES) {
            widgets.push(text(
                Anchor::BottomLeft,
                [MARGIN_PX, y],
                line.clone(),
                TEXT_PX - 2.0,
            ));
            y -= TEXT_PX + 2.0;
        }
        if !notice.is_empty() {
            widgets.push(text(
                Anchor::Center,
                [0.0, -NOTICE_OVER_PX],
                notice.to_owned(),
                TEXT_PX + 2.0,
            ));
        }
        widgets
    }

    /// The line about voices: that the player is being heard, or why not,
    /// and who is speaking nearby. `None` when there is nothing to say.
    pub fn voice_widget(talking: bool, problem: &str, speaking: &[String]) -> Option<PlacedWidget> {
        let mut parts = Vec::new();
        if !problem.is_empty() {
            parts.push(format!("Nobody hears you: {problem}"));
        } else if talking {
            parts.push("You are speaking".to_owned());
        }
        if !speaking.is_empty() {
            parts.push(format!("Speaking: {}", speaking.join(", ")));
        }
        (!parts.is_empty()).then(|| PlacedWidget {
            anchor: Anchor::BottomLeft,
            offset_px: [MARGIN_PX, -VOICE_ABOVE_PX],
            widget: Widget::Text {
                text: parts.join("  |  "),
                size_px: TEXT_PX - 2.0,
                color: WHITE,
            },
        })
    }

    /// Something the player is told, at the top from the middle on, a line down so that
    /// it clears the money. What is too long for that starts further left.
    pub fn told(words: String) -> PlacedWidget {
        let width = text_width_px(&words, TEXT_PX);
        PlacedWidget {
            anchor: Anchor::TopCenter,
            offset_px: [(TOLD_ROOM_PX - width).min(0.0), MARGIN_PX + TEXT_PX + 12.0],
            widget: Widget::Text {
                text: words,
                size_px: TEXT_PX,
                color: WHITE,
            },
        }
    }

    /// Whether something the player is told has room on a screen as wide as that.
    pub(crate) fn told_fits(words: &str, wide_px: f32) -> bool {
        let ends_px = (wide_px * 0.5 + TOLD_ROOM_PX).min(wide_px - CLOCK_ROOM_PX);
        text_width_px(words, TEXT_PX) <= ends_px - MARGIN_PX
    }

    /// The widgets of an open list: a heading, what was said, and the choices.
    /// The wheel of what can be held is none: `Ring` lays that out.
    pub fn list_widgets(&self, lines: &[String]) -> Vec<PlacedWidget> {
        if super::is_wheel(lines) {
            return Vec::new();
        }
        let top_px = panel_top_px(self.crowded, lines.len());
        // What somebody says may go on for more than a line, up to what can be chosen.
        let is_choice = |line: &String| {
            let words = line.trim_start_matches("> ");
            words.starts_with(|it: char| it.is_ascii_digit())
        };
        let said = match lines.get(1) {
            Some(first) if !first.is_empty() => {
                let first_choice = lines.iter().skip(1).position(is_choice);
                first_choice.map_or(1, |lines| lines.max(1))
            }
            _ => 1,
        };
        lines
            .iter()
            .enumerate()
            .filter(|(_, line)| !line.is_empty())
            .map(|(number, line)| PlacedWidget {
                anchor: Anchor::TopLeft,
                offset_px: [MARGIN_PX, top_px + PANEL_LINE_PX * number as f32],
                widget: Widget::Text {
                    text: line.clone(),
                    size_px: if number == 0 { TEXT_PX + 4.0 } else { TEXT_PX },
                    color: match number {
                        _ if line.starts_with("> ") => MARKED_LINE,
                        _ if (1..=said).contains(&number) => SOFT,
                        _ => WHITE,
                    },
                },
            })
            .collect()
    }

    /// Whether the interface has to be laid out for a phone: a touch screen's
    /// buttons are shown, or the window is too low for a list and the map one
    /// over the other, or too narrow for both side by side. Larger words need more of it:
    /// `text_scale` is how much larger than usual they are.
    pub fn is_crowded(buttons: bool, viewport: Viewport, text_scale: f32) -> bool {
        let scale = viewport.scale_factor.max(0.1) * text_scale.max(0.1);
        let logical_px = |side_px: u32| side_px as f32 / scale;
        buttons
            || logical_px(viewport.height_px) < LOW_SCREEN_PX
            || logical_px(viewport.width_px) < NARROW_SCREEN_PX
    }

    /// Draws widgets larger, each as much farther from its anchor. Pictures
    /// keep their size, and what has none of its own is told by
    /// [`ow_port_ui::UiFrame::enlarged`].
    pub fn enlarge(widgets: &mut [PlacedWidget], scale: f32) {
        for placed in widgets {
            placed.offset_px = placed.offset_px.map(|offset| offset * scale);
            if let Widget::Text { size_px, .. } = &mut placed.widget {
                *size_px *= scale;
            }
        }
    }

    /// The widgets for a player's status. `typing` is the name being
    /// typed into the search, while one is, and `guidance` a line about
    /// the way to a place, or empty.
    pub fn widgets(
        &self,
        status: &PlayerStatus,
        typing: Option<&str>,
        guidance: &str,
    ) -> Vec<PlacedWidget> {
        let text = |anchor, offset_px, text: String, size_px, color| PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text,
                size_px,
                color,
            },
        };
        let mut widgets = Vec::new();

        // The task in hand, top left.
        let mut y = MARGIN_PX;
        // Nobody can say how many steps a mission has.
        let is_mission = status.scenario_step.1 == 0 && !status.scenario_text.is_empty();
        if !status.scenario_title.is_empty() && (status.scenario_step.1 > 0 || is_mission) {
            let step = if is_mission {
                status.scenario_title.clone()
            } else if status.scenario_step.0 > 0 {
                format!(
                    "{}  ({} of {})",
                    status.scenario_title, status.scenario_step.0, status.scenario_step.1
                )
            } else {
                format!("{}  (done)", status.scenario_title)
            };
            widgets.push(text(Anchor::TopLeft, [MARGIN_PX, y], step, TEXT_PX, SOFT));
            y += TEXT_PX + 8.0;
            if status.scenario_text.is_empty() {
                widgets.push(text(
                    Anchor::TopLeft,
                    [MARGIN_PX, y],
                    "All done. Carry on as you like.".to_owned(),
                    TEXT_PX + 4.0,
                    WHITE,
                ));
            } else {
                widgets.push(text(
                    Anchor::TopLeft,
                    [MARGIN_PX, y],
                    status.scenario_text.clone(),
                    TEXT_PX + 4.0,
                    WHITE,
                ));
                y += TEXT_PX + 14.0;
                // Nor how much of what it asks for is done.
                if !is_mission {
                    widgets.push(PlacedWidget {
                        anchor: Anchor::TopLeft,
                        offset_px: [MARGIN_PX, y],
                        widget: Widget::Progress {
                            fraction: status.scenario_progress.clamp(0.0, 1.0),
                            label: String::new(),
                        },
                    });
                }
            }
        }

        widgets.extend(self.list_widgets(&status.panel));

        // The search, or the way to what was found, top middle, a line
        // down so that it clears the money however long it is.
        let finding = match typing {
            // The list of what was found has it at its head.
            Some(_) if !status.panel.is_empty() => String::new(),
            Some(name) => format!("Find: {name}_"),
            None => guidance.to_owned(),
        };
        // A long list on a low screen is where the news would be.
        let covered = self.crowded && status.panel.len() > LINES_FIT;
        if !covered {
            // The way on foot, and under it the bus that is quicker.
            for (row, line) in finding.lines().enumerate() {
                let mut line = Self::told(line.to_owned());
                line.offset_px[1] += row as f32 * (TEXT_PX + GUIDE_GAP_PX);
                widgets.push(line);
            }
        }

        // How the police stand to the player, over that.
        let police = police_words(status.police);
        if !police.is_empty() {
            let is_seen = matches!(status.police, Police::Sought { is_seen: true, .. });
            let mut line = Self::told(police.to_owned());
            line.offset_px[1] = MARGIN_PX;
            if let Widget::Text { color, .. } = &mut line.widget
                && !is_seen
            {
                *color = SOFT;
            }
            widgets.push(line);
        }

        // Money, top right.
        if !status.watches.is_empty() {
            let mut line = Self::told(format!("You watch {}", status.watches));
            line.offset_px[1] = MARGIN_PX;
            widgets.push(line);
        } else if status.activity != PlayerActivity::Waiting {
            widgets.push(text(
                Anchor::TopRight,
                [-MARGIN_PX, MARGIN_PX],
                ow_inventory::money_text(status.money_cents),
                TEXT_PX,
                WHITE,
            ));
        }

        if status.activity == PlayerActivity::Waiting {
            widgets.push(text(
                Anchor::Center,
                [0.0, 60.0],
                if status.prompt.is_empty() {
                    "Loading the ground around you...".to_owned()
                } else {
                    status.prompt.clone()
                },
                TEXT_PX + 2.0,
                WHITE,
            ));
        }
        // What the player is told or offered, in the middle above the
        // bars: a sentence to a line when it is long, the last lowest.
        // The wheel is drawn there while it is open.
        let prompt = if super::is_wheel(&status.panel) {
            ""
        } else {
            &status.prompt
        };
        let mut lines = prompt_lines(prompt);
        if self.crowded {
            lines = packed(lines);
        }
        let size = TEXT_PX + 4.0;
        for (above, line) in lines.iter().rev().enumerate() {
            let width = text_width_px(line, size);
            widgets.push(text(
                Anchor::BottomCenter,
                [-width * 0.5, -110.0 - above as f32 * (size + 6.0)],
                line.clone(),
                size,
                WHITE,
            ));
        }

        if self.past || (self.crowded && !status.panel.is_empty()) {
            // The open list needs the room of all the rest.
            return widgets;
        }

        // Health and stamina, bottom middle.
        widgets.push(PlacedWidget {
            anchor: Anchor::BottomCenter,
            offset_px: [-160.0, -64.0],
            widget: Widget::Progress {
                fraction: status.health.clamp(0.0, 1.0),
                label: "Health".to_owned(),
            },
        });
        widgets.push(PlacedWidget {
            anchor: Anchor::BottomCenter,
            offset_px: [20.0, -64.0],
            widget: Widget::Progress {
                fraction: status.stamina.clamp(0.0, 1.0),
                label: "Stamina".to_owned(),
            },
        });

        // Too cold or too hot, over the bars.
        let warmth = match status.warmth {
            cold if cold <= -1.0 => "Too cold: get dry and warm up",
            hot if hot >= 1.0 => "Overheated: stop running for a while",
            _ => "",
        };
        if !warmth.is_empty() {
            let width = text_width_px(warmth, TEXT_PX);
            widgets.push(text(
                Anchor::BottomCenter,
                [-width * 0.5, -106.0],
                warmth.to_owned(),
                TEXT_PX,
                SOFT,
            ));
        }

        // What hurts, over the bars, the worst first.
        let sore = sore_words(&status.injuries);
        if !sore.is_empty() {
            let size = TEXT_PX;
            let width = text_width_px(&sore, size);
            widgets.push(text(
                Anchor::BottomCenter,
                [-width * 0.5, -86.0],
                sore,
                size,
                SOFT,
            ));
        }

        // Speed, above the map.
        let has_bar = widgets.iter().any(|placed| {
            placed.anchor == Anchor::TopLeft && matches!(placed.widget, Widget::Progress { .. })
        });
        // The map keeps its size when the rest is drawn smaller, so there it counts for more.
        let side = self.map.side as f32 / (1.0 - self.smaller);
        let speed = match status.activity {
            PlayerActivity::Driving => {
                let gear = match status.gear {
                    gear if gear < 0 => "R".to_owned(),
                    gear => gear.to_string(),
                };
                let is_electric = status.engine_rpm <= 0.0;
                let km_h = status.speed_m_s.abs() * 3.6;
                let mut line = match (is_electric, status.gear < 0) {
                    (false, _) => {
                        format!(
                            "{km_h:.0} km/h   gear {gear}   {:.0} rpm",
                            status.engine_rpm
                        )
                    }
                    (true, true) => format!("{km_h:.0} km/h   electric   R"),
                    (true, false) => format!("{km_h:.0} km/h   electric"),
                };
                if status.vehicle_damage >= 0.995 {
                    line.push_str("   wrecked");
                } else if status.vehicle_damage > 0.005 {
                    line.push_str(&format!(
                        "   car {:.0}%",
                        (1.0 - status.vehicle_damage) * 100.0
                    ));
                }
                if status.fuel >= 0.0 {
                    line.push_str(&format!(
                        "   {} {:.0}%",
                        if is_electric { "charge" } else { "fuel" },
                        (status.fuel.clamp(0.0, 1.0) * 100.0).ceil()
                    ));
                }
                line
            }
            PlayerActivity::Swimming => format!("Swimming  {:.1} m/s", status.speed_m_s),
            PlayerActivity::OnWheel => format!("{:.0} m up", status.above_m),
            PlayerActivity::AtGame => "Playing a game".to_owned(),
            PlayerActivity::Surfing => format!("Surfing  {:.0} km/h", status.speed_m_s * 3.6),
            PlayerActivity::Diving => format!(
                "Diving  {:.1} m/s   breath {:.0}%",
                status.speed_m_s.hypot(status.climb_m_s),
                status.air.clamp(0.0, 1.0) * 100.0
            ),
            PlayerActivity::Submerged => format!(
                "Submersible  {:.1} km/h   {:.0} m down   {:+.1} m/s",
                status.speed_m_s.abs() * 3.6,
                (-status.above_m).max(0.0),
                status.climb_m_s
            ),
            PlayerActivity::Paddling | PlayerActivity::Kayaking => {
                format!("Paddling  {:.1} km/h", status.speed_m_s.abs() * 3.6)
            }
            PlayerActivity::Sailing => sailing("Sailing", status),
            PlayerActivity::Windsurfing => sailing("Windsurfing", status),
            PlayerActivity::OnLift => format!("{:+.1} m/s", status.speed_m_s),
            PlayerActivity::Boating
            | PlayerActivity::JetSkiing
            | PlayerActivity::Riding
            | PlayerActivity::OnBus
            | PlayerActivity::DrivingTrain
            | PlayerActivity::Passenger
            | PlayerActivity::OnTrain
            | PlayerActivity::Rescued
            | PlayerActivity::OnCarousel => {
                let mut line = format!("{:.0} km/h", status.speed_m_s.abs() * 3.6);
                if status.fuel >= 0.0 {
                    line.push_str(&format!(
                        "   fuel {:.0}%",
                        (status.fuel.clamp(0.0, 1.0) * 100.0).ceil()
                    ));
                }
                line
            }
            activity
                if matches!(
                    activity,
                    PlayerActivity::Flying | PlayerActivity::Helicopter
                ) || activity.airborne() =>
            {
                // Speed along the path, height over the ground or sea, and
                // the rate of climb or descent.
                let mut line = format!(
                    "{}  {:.0} km/h   {:.0} m up   {:+.1} m/s",
                    match activity {
                        PlayerActivity::Flying => "Flying",
                        PlayerActivity::Helicopter => "Helicopter",
                        PlayerActivity::Freefall => "Freefall",
                        PlayerActivity::Wingsuit => "Wingsuit",
                        PlayerActivity::Parachute => "Parachute",
                        PlayerActivity::Jetpack => "Jetpack",
                        _ => "On the line",
                    },
                    status.speed_m_s.hypot(status.climb_m_s) * 3.6,
                    status.above_m,
                    status.climb_m_s
                );
                if status.fuel >= 0.0 {
                    line.push_str(&format!(
                        "   fuel {:.0}%",
                        status.fuel.clamp(0.0, 1.0) * 100.0
                    ));
                }
                line
            }
            _ => format!("{:.1} m/s", status.speed_m_s),
        };
        let (anchor, speed_px, map_px) = if self.crowded {
            let top_px = HIGH_MAP_TOP_PX + if has_bar { UNDER_BAR_PX } else { 0.0 };
            (
                Anchor::TopLeft,
                [MARGIN_PX, top_px - SPEED_OVER_MAP_PX],
                [MARGIN_PX, top_px],
            )
        } else {
            (
                Anchor::BottomRight,
                [-MARGIN_PX, -(MARGIN_PX + side + 30.0)],
                [-MARGIN_PX, -(MARGIN_PX + 24.0)],
            )
        };
        // How an aeroplane is rigged stands in a line of its own, out of the way of the craft.
        let rigged = (status.rigging.as_ref())
            .map(rigged)
            .filter(|line| !line.is_empty());
        if let Some(line) = rigged {
            let at_px = if self.crowded {
                [MARGIN_PX, map_px[1] + side + RIGGED_APART_PX]
            } else {
                [speed_px[0], speed_px[1] - RIGGED_APART_PX]
            };
            widgets.push(text(anchor, at_px, line, TEXT_PX, WHITE));
        }
        widgets.push(text(anchor, speed_px, speed, TEXT_PX, WHITE));
        widgets.push(PlacedWidget {
            anchor,
            offset_px: map_px,
            widget: self.map.widget(),
        });
        widgets
    }
}

/// How an aeroplane is rigged: how hard a jet's engines run, its flaps and its wheels.
fn rigged(rigging: &FlownRigging) -> String {
    let mut words = Vec::new();
    if rigging.folds {
        let percent = rigging.runs.clamp(0.0, 1.0) * 100.0;
        words.push(format!("power {percent:.0}%"));
    }
    match rigging.flaps {
        0 => {}
        1 => words.push("flaps for take-off".to_owned()),
        _ => words.push("flaps for landing".to_owned()),
    }
    if rigging.folds {
        let to = f32::from(u8::from(rigging.wheels));
        let word = if (rigging.wheels_out - to).abs() > 0.02 {
            "wheels moving"
        } else if rigging.wheels {
            "wheels down"
        } else {
            "wheels up"
        };
        words.push(word.to_owned());
    }
    words.join("   ")
}

/// How fast somebody goes with a sail, `how` they do it, and what wind they have to go by.
fn sailing(how: &str, status: &PlayerStatus) -> String {
    format!(
        "{how}  {:.0} km/h   wind {:.0} km/h from the {}",
        status.speed_m_s.abs() * 3.6,
        status.weather.wind_speed_m_s() * 3.6,
        status.weather.wind_from()
    )
}

/// How the police stand to a player, in a few words; nothing while they have no quarrel.
fn police_words(police: Police) -> &'static str {
    match police {
        Police::Calm => "",
        Police::Warned => "The police have an eye on you",
        Police::Sought {
            wanted: 0..=1,
            is_seen: true,
        } => "The police see you",
        Police::Sought {
            wanted: 0..=1,
            is_seen: false,
        } => "The police are looking for you",
        Police::Sought { is_seen: true, .. } => "Several officers are after you and see you",
        Police::Sought { is_seen: false, .. } => "Several officers are looking for you",
    }
}

/// What to say of a body with these regions sore, each from 0 to 255 in the
/// order they are sent: nothing when none is worth a word.
fn sore_words(injuries: &[u8; 4]) -> String {
    let mut sore: Vec<(u8, &str)> = injuries
        .iter()
        .copied()
        .zip(ow_bodies::Region::ALL.map(ow_bodies::Region::name))
        .filter(|(how, _)| *how >= WORTH_SAYING)
        .collect();
    sore.sort_by_key(|(how, _)| std::cmp::Reverse(*how));
    if sore.is_empty() {
        return String::new();
    }
    let words: Vec<String> = sore
        .into_iter()
        .map(|(how, name)| {
            if how >= BADLY {
                format!("{name} (badly)")
            } else {
                name.to_owned()
            }
        })
        .collect();
    format!("Hurt: {}", words.join(", "))
}

/// What a number is not parted from by the end of a line.
const UNITS: [&str; 8] = ["s", "min", "h", "m", "km", "km/h", "m/s", "C"];

/// The words of a line, with a number and its unit as one.
fn words_of(line: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for word in line.split_whitespace() {
        let is_unit = UNITS.contains(&word.trim_end_matches(['.', ',', ':', ';']));
        match words.last_mut() {
            Some(last) if is_unit && last.ends_with(|it: char| it.is_ascii_digit()) => {
                last.push(' ');
                last.push_str(word);
            }
            _ => words.push(word.to_owned()),
        }
    }
    words
}

/// A line broken between its words so that each part is at most `room_px` wide, where a word
/// allows it.
pub(crate) fn broken_to(line: &str, room_px: f32, size_px: f32) -> Vec<String> {
    broken_by(line, |_| room_px, size_px)
}

/// A line broken as [`broken_to`] does, where each part has a room of its own, in logical
/// pixels by how many parts are before it.
fn broken_by(line: &str, room_at: impl Fn(usize) -> f32, size_px: f32) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for word in words_of(line) {
        let room_px = room_at(parts.len().saturating_sub(1));
        match parts.last_mut() {
            Some(part) if text_width_px(&format!("{part} {word}"), size_px) <= room_px => {
                part.push(' ');
                part.push_str(&word);
            }
            _ => parts.push(word),
        }
    }
    parts
}

/// A prompt as the lines it is shown in: whole when it is short, and a
/// sentence to a line when it is long.
pub(crate) fn prompt_lines(prompt: &str) -> Vec<String> {
    if prompt.is_empty() {
        return Vec::new();
    }
    if prompt.chars().count() <= PROMPT_LINE_CHARS {
        return vec![prompt.to_owned()];
    }
    let mut lines = Vec::new();
    let mut rest = prompt;
    while let Some(end) = rest.find(". ") {
        let (sentence, after) = rest.split_at(end + 1);
        lines.push(sentence.trim().to_owned());
        rest = after.trim_start();
    }
    if !rest.is_empty() {
        lines.push(rest.to_owned());
    }
    lines
}

/// Lines over one another, the lowest first, with those of one size and colour made one.
fn run_together(lines: Vec<PlacedWidget>) -> Vec<PlacedWidget> {
    let mut joined: Vec<PlacedWidget> = Vec::with_capacity(lines.len());
    for placed in lines {
        if let Widget::Text {
            text: above,
            size_px: above_px,
            color: above_color,
        } = &placed.widget
            && let Some(Widget::Text {
                text,
                size_px,
                color,
            }) = joined.last_mut().map(|last| &mut last.widget)
            && *above_px == *size_px
            && above_color == color
        {
            *text = format!("{above} {text}");
            continue;
        }
        joined.push(placed);
    }
    joined
}

/// Lines of a prompt with short ones put together, for a screen with little height.
fn packed(lines: Vec<String>) -> Vec<String> {
    let mut packed: Vec<String> = Vec::with_capacity(lines.len());
    for line in lines {
        match packed.last_mut() {
            Some(last) if last.chars().count() + 1 + line.chars().count() <= PROMPT_LINE_CHARS => {
                last.push(' ');
                last.push_str(&line);
            }
            _ => packed.push(line),
        }
    }
    packed
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, RoadPoint};

    fn road(kind: RoadKind, points: &[(f64, f64)]) -> Road {
        Road {
            points: points
                .iter()
                .map(|(latitude, longitude)| RoadPoint {
                    point: GeoPoint::new(*longitude, *latitude),
                    height_m: 0.0,
                })
                .collect(),
            width_m: 8.0,
            kind,
            ..Road::default()
        }
    }

    #[test]
    fn what_is_told_begins_inside_a_small_window() {
        let words = "Or bus 2 to Ocean Avenue from Wilshire & 17th, 150 m south-east";
        for wide_px in [800.0, 1_280.0] {
            let mut widgets = [Hud::told(words.to_owned())];
            Hud::break_words(&mut widgets, wide_px, 0.0);
            let Widget::Text { text, size_px, .. } = &widgets[0].widget else {
                panic!("no text");
            };
            let begins_px = wide_px * 0.5 + widgets[0].offset_px[0];
            assert!(begins_px >= MARGIN_PX - 0.1, "{begins_px} of {wide_px}");
            let ends_px = begins_px + text_width_px(text, *size_px);
            assert!(ends_px <= wide_px * 0.5 + TOLD_ROOM_PX + 0.1, "{ends_px}");
            assert_eq!(*size_px == TEXT_PX, wide_px > 1_000.0);
        }
    }

    #[test]
    fn words_about_keys_are_broken_in_a_narrow_window_and_clear_of_the_credits() {
        let said = "Space takes the picture, V turns it round, P puts it away.\nG blurs.";
        let words = |wide_px, credits_px| {
            let mut placed = [PlacedWidget {
                anchor: Anchor::BottomCenter,
                offset_px: [-200.0, -52.0],
                widget: Widget::Text {
                    text: said.to_owned(),
                    size_px: 16.0,
                    color: [1.0; 4],
                },
            }];
            Hud::break_words(&mut placed, wide_px, credits_px);
            let [placed] = placed;
            let Widget::Text { text, .. } = placed.widget else {
                unreachable!()
            };
            (text, placed.offset_px)
        };
        let (wide, [_, up_px]) = words(1600.0, 34.0);
        assert_eq!(
            (wide.as_str(), up_px),
            (said, -52.0),
            "a wide window is as it was"
        );
        let (narrow, [left_px, up_px]) = words(360.0, 90.0);
        assert!(narrow.lines().count() > 2, "{narrow}");
        for line in narrow.lines() {
            assert!(text_width_px(line, 16.0) <= 360.0, "{line}");
        }
        assert!(left_px >= -180.0 && up_px < -90.0, "{left_px} {up_px}");
        assert_eq!(narrow.replace('\n', " "), said.replace('\n', " "));
    }

    #[test]
    fn a_long_line_of_a_list_is_written_smaller_in_a_narrow_window() {
        let lines = [
            "Salt Tide Trading Post, your shop. You have $2360.00.",
            "Dara: It is yours. I will keep the counter, and the till is for you.",
            "1 Leave",
        ]
        .map(str::to_owned);
        let usual = Hud::new().list_widgets(&lines);
        let mut wide = usual.clone();
        Hud::fit_lines(&mut wide, (1280.0, 720.0));
        assert_eq!(wide, usual);
        let mut narrow = usual.clone();
        Hud::fit_lines(&mut narrow, (480.0, 720.0));
        for (now, before) in narrow.iter().zip(&usual) {
            assert_eq!(now.offset_px, before.offset_px);
            let Widget::Text { text, size_px, .. } = &now.widget else {
                panic!("a line is text");
            };
            assert!(text_width_px(text, *size_px) <= 480.0 - 2.0 * MARGIN_PX + 0.1);
        }
        assert_eq!(narrow[2], usual[2], "a short one stays as it is");
    }

    #[test]
    fn a_notice_stands_in_the_middle_of_any_window() {
        let notice = "The connection is poor. Other people are shown a little late.";
        for (wide_px, most_lines) in [(1280.0, 1), (844.0, 1), (360.0, 3)] {
            let mut widgets = Hud::talk_widgets(&[], None, None, notice, &|_| {});
            Hud::fit_lines(&mut widgets, (wide_px, 720.0));
            let Widget::Text { text, size_px, .. } = widgets[0].widget.clone() else {
                panic!("a notice is text");
            };
            let lines = text.lines().count();
            assert!(lines <= most_lines, "{text}");
            let (left_px, wide) = (widgets[0].offset_px[0], block_width_px(&text, size_px));
            assert!(
                (left_px + 0.5 * wide).abs() < 0.1 && wide < wide_px,
                "{text}"
            );
            let lowest_px = widgets[0].offset_px[1] + size_px * LINE_SHARE * lines as f32;
            assert!(lowest_px <= 0.0, "{text:?} reaches down to {lowest_px}");
            // Turned round for whoever reads from the right it stays there.
            Hud::mirror(&mut widgets, 0.0);
            assert!((widgets[0].offset_px[0] - left_px).abs() < 0.1, "{text}");
        }
        // Beside a small map at the left of a low window it keeps clear of that.
        let mut widgets = Hud::talk_widgets(&[], None, None, notice, &|_| {});
        widgets.push(PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [15.0, 93.0],
            widget: Widget::Image {
                width_px: 148,
                height_px: 148,
                revision: 1,
                rgba: Vec::new().into(),
            },
        });
        // The speed stands over the map.
        widgets.push(PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [15.0, 70.0],
            widget: Widget::Text {
                text: "0.0 m/s".to_owned(),
                size_px: 18.0,
                color: WHITE,
            },
        });
        Hud::fit_lines(&mut widgets, (640.0, 390.0));
        assert!(widgets[0].offset_px[0] + 320.0 > 15.0 + 148.0);
        // And it stands beside an open list.
        let hud = Hud::new();
        let list = [
            "What is on",
            "",
            "1 Begin one",
            "2 What time is it?",
            "0 Close",
        ];
        let list = hud.list_widgets(&list.map(str::to_owned));
        let ends_px = (list.iter())
            .map(|line| match &line.widget {
                Widget::Text { text, size_px, .. } => MARGIN_PX + text_width_px(text, *size_px),
                _ => 0.0,
            })
            .fold(0.0, f32::max);
        let mut widgets = Hud::talk_widgets(&[], None, None, notice, &|_| {});
        widgets.extend(list);
        Hud::fit_lines(&mut widgets, (960.0, 540.0));
        let Widget::Text { text, size_px, .. } = &widgets[0].widget else {
            panic!("a notice is text");
        };
        let from_px = 480.0 + widgets[0].offset_px[0];
        assert!(from_px > ends_px, "{text}");
        assert!(from_px + block_width_px(text, *size_px) < 960.0, "{text}");
    }

    #[test]
    fn what_was_said_stands_beside_the_bars() {
        let said = [
            "* Bo joined.",
            "* Thank you. Whoever keeps order here is told of Ann Lee.",
        ];
        for wide_px in [960.0, 1280.0] {
            let mut widgets = Hud::new().widgets(&PlayerStatus::default(), None, "");
            widgets.extend(Hud::talk_widgets(
                &said.map(str::to_owned),
                None,
                None,
                "",
                &|_| {},
            ));
            Hud::clear_talk(&mut widgets, wide_px);
            let mut above_px = f32::MAX;
            for placed in widgets.iter().filter(|it| it.anchor == Anchor::BottomLeft) {
                let Widget::Text { text, size_px, .. } = &placed.widget else {
                    continue;
                };
                let right_px = placed.offset_px[0] + block_width_px(text, *size_px);
                assert!(right_px < 0.5 * wide_px - 160.0, "{text}");
                assert!(placed.offset_px[1] <= above_px, "{text}");
                let tall_px = size_px * LINE_SHARE * text.lines().count() as f32;
                above_px = placed.offset_px[1] - tall_px + size_px * (LINE_SHARE - 1.0) + 2.0;
            }
        }
    }

    #[test]
    fn a_long_offer_is_broken_beside_the_map_of_a_usual_window() {
        let status = PlayerStatus {
            activity: PlayerActivity::Boating,
            prompt: "Missing: windscreen, foredeck, rear seat. Loose: outboard motor, helm seat, seat and 1 more. Press 2 to mend it for \
                     $491.74 (you cannot pay), E to get out"
                .to_owned(),
            ..PlayerStatus::default()
        };
        let mut widgets = Hud::new().widgets(&status, None, "");
        Hud::break_lines(&mut widgets, (960.0, 540.0));
        for placed in &widgets {
            if let (Anchor::BottomCenter, Widget::Text { text, size_px, .. }) =
                (placed.anchor, &placed.widget)
            {
                let right_px = 480.0 + placed.offset_px[0] + text_width_px(text, *size_px);
                let bottom_px = placed.offset_px[1];
                let from_right_px = low_right_px(&widgets, bottom_px - size_px, bottom_px);
                let is_clear = right_px < 960.0 - from_right_px;
                assert!(is_clear, "{text}");
            }
        }
    }

    #[test]
    fn what_hurts_is_said_worst_first() {
        assert_eq!(sore_words(&[0, 5, 0, 0]), "");
        assert_eq!(sore_words(&[0, 60, 0, 200]), "Hurt: legs (badly), chest");
    }

    #[test]
    fn a_line_on_the_map_is_every_pixel_whose_middle_is_within_it() {
        let ends = [
            ((10.0, 12.0), (50.3, 47.9)),
            ((-40.0, 30.0), (120.0, 31.0)),
            ((30.0, -9.0), (30.4, 80.0)),
            ((20.0, 60.0), (55.5, 20.1)),
            ((30.0, 30.0), (30.0, 30.0)),
            ((12.0, 40.2), (52.0, 40.9)),
        ];
        for (a, b) in ends {
            for width in [1.0_f32, 2.2, 7.5] {
                let mut map = Minimap::new(64, 200.0);
                map.line(a, b, width, Palette::USUAL.road);
                let mut plain = Minimap::new(64, 200.0);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                for y in 0..64 {
                    for x in 0..64 {
                        let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                        let along =
                            ((px * dx + py * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                        let (ex, ey) = (px - dx * along, py - dy * along);
                        if ex * ex + ey * ey <= width * width * 0.25 {
                            plain.put(x, y, Palette::USUAL.road);
                        }
                    }
                }
                assert!(map.pixels == plain.pixels, "{a:?} {b:?} {width}");
            }
        }
    }

    #[test]
    fn friends_beyond_the_small_map_stand_at_its_rim_and_marks_have_corners() {
        let center = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let far_north = MapSign {
            at: Geodetic::from_degrees(34.1, -118.5, 0.0),
            shape: MapShape::Friend,
        };
        let near_east = MapSign {
            at: Geodetic::from_degrees(34.0, -118.499, 0.0), // 92 m
            shape: MapShape::Mark,
        };
        let mut map = Minimap::new(160, 200.0);
        let signs = [far_north, near_east];
        map.draw(center, 0.0, [].into_iter(), (&[], &signs), &[], |_, _| {
            false
        });
        assert_eq!(map.pixel(80, 9), FRIEND);
        assert_eq!(map.pixel(80 + 36, 80), MARKED);
        // What is off to its corner is a part of a disc and not of a mark.
        assert_eq!(map.pixel(80 + 3, 9 + 3), FRIEND);
        assert_eq!(map.pixel(80 + 36 + 3, 80 + 3), Palette::USUAL.land);
    }

    #[test]
    fn north_is_a_letter_and_the_next_place_to_go_to_a_ring() {
        let place = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let goal = [MapSign {
            at: Geodetic::from_degrees(34.0, -118.499, 0.0), // 92 m
            shape: MapShape::Goal,
        }];
        let count = |signs: &[MapSign], color: [u8; 4]| {
            let mut map = Minimap::new(160, 200.0);
            map.draw(place, 0.0, [].into_iter(), (&[], signs), &[], |_, _| false);
            let all = (0..160).flat_map(|y| (0..160).map(move |x| (x, y)));
            all.filter(|(x, y)| map.pixel(*x, *y) == color).count()
        };
        assert!(count(&goal, GOAL) > 20);
        assert_eq!(count(&[], GOAL), 0);
        assert!(count(&[], Palette::USUAL.north) > 30);
    }

    #[test]
    fn the_map_turns_with_the_heading_and_shows_roads_water_and_marks() {
        let center = Geodetic::from_degrees(34.0, -118.5, 0.0);
        // 0.001 degrees of latitude is about 111 m.
        let north_road = road(RoadKind::Major, &[(34.0, -118.5), (34.002, -118.5)]);
        let mark = Geodetic::from_degrees(34.0, -118.499, 0.0); // 92 m east
        let south_is_sea = |latitude: f64, _: f64| latitude < center.latitude_rad - 1e-5;

        let mut map = Minimap::new(160, 200.0);
        map.draw(
            center,
            0.0,
            [&north_road].into_iter(),
            (&[mark], &[]),
            &[],
            south_is_sea,
        );
        // Facing north: the road runs up from the middle, the sea is below.
        assert_eq!(map.pixel(80, 30), Palette::USUAL.main_road);
        assert_eq!(map.pixel(40, 30), Palette::USUAL.land);
        assert_eq!(map.pixel(60, 130), Palette::USUAL.water);
        assert_eq!(map.pixel(80 + 37, 80), [214, 40, 34, 255]);
        // Outside the round face nothing is drawn.
        assert_eq!(map.pixel(2, 2), [0; 4]);
        let first = map.widget();

        // A way to follow is drawn over everything but the marks.
        let east = Geodetic::new(
            center.latitude_rad,
            center.longitude_rad + 100.0 / (EARTH_RADIUS_M * center.latitude_rad.cos()),
            0.0,
        );
        map.draw(
            center,
            0.0,
            [&north_road].into_iter(),
            (&[], &[]),
            &[center, east],
            south_is_sea,
        );
        assert_eq!(map.pixel(100, 80), Palette::USUAL.way);
        assert_eq!(
            map.pixel(125, 80),
            Palette::USUAL.way,
            "the ring at the end"
        );

        // Facing east: the road now runs off to the left, the sea is right.
        map.draw(
            center,
            std::f64::consts::FRAC_PI_2,
            [&north_road].into_iter(),
            (&[mark], &[]),
            &[],
            south_is_sea,
        );
        assert_eq!(map.pixel(30, 80), Palette::USUAL.main_road);
        assert_eq!(map.pixel(130, 60), Palette::USUAL.water);
        assert_eq!(map.pixel(80, 80 - 37), [214, 40, 34, 255]);
        let Widget::Image {
            revision,
            rgba,
            width_px,
            ..
        } = map.widget()
        else {
            panic!("the map is an image");
        };
        assert_eq!(revision, 3);
        assert_eq!(rgba.len(), 160 * 160 * 4);
        assert_eq!(width_px, 160);
        assert_ne!(first, map.widget());
    }

    #[test]
    fn the_interface_says_what_the_player_needs() {
        let mut hud = Hud::new();
        assert!(hud.map_is_due());
        assert!(!hud.map_is_due());
        let status = PlayerStatus {
            activity: PlayerActivity::Driving,
            speed_m_s: 10.0,
            gear: 2,
            engine_rpm: 3_000.0,
            health: 1.0,
            stamina: 0.5,
            warmth: 1.0,
            prompt: "Press E to get out".to_owned(),
            scenario_title: "Controls: driving".to_owned(),
            scenario_text: "Reach 50 km/h.".to_owned(),
            scenario_progress: 0.72,
            scenario_step: (3, 5),
            ..PlayerStatus::default()
        };
        let widgets = hud.widgets(&status, None, "");
        let texts: Vec<&str> = widgets
            .iter()
            .filter_map(|placed| match &placed.widget {
                Widget::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert!(texts.contains(&"Controls: driving  (3 of 5)"));
        assert!(texts.contains(&"Overheated: stop running for a while"));
        assert!(texts.contains(&"Reach 50 km/h."));
        assert!(texts.contains(&"Press E to get out"));
        assert!(
            texts
                .iter()
                .any(|text| text.starts_with("36 km/h   gear 2"))
        );
        assert_eq!(
            widgets
                .iter()
                .filter(|placed| matches!(placed.widget, Widget::Progress { .. }))
                .count(),
            3
        );
        assert!(
            widgets
                .iter()
                .any(|placed| matches!(placed.widget, Widget::Image { .. }))
        );

        // An open list, money, and the search or the way.
        let shopping = PlayerStatus {
            activity: PlayerActivity::OnFoot,
            money_cents: 24_817,
            panel: vec![
                "Quiet Wave Pantry, a grocer. You have $248.17.".to_owned(),
                "Sam: Anything else?".to_owned(),
                "1 Bottle of water: $1.83".to_owned(),
                "0 Leave".to_owned(),
            ],
            ..PlayerStatus::default()
        };
        let texts = |widgets: &[PlacedWidget]| -> Vec<String> {
            widgets
                .iter()
                .filter_map(|placed| match &placed.widget {
                    Widget::Text { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .collect()
        };
        let sky = Hud::sky_line(
            &PlayerStatus {
                // 22:00 UTC is 14:06 by the sun at 118.5 degrees west.
                world_seconds: 22.0 * 3_600.0,
                ..PlayerStatus::default()
            },
            -118.5,
        );
        assert_eq!(texts(&[sky]), vec!["14:06  clear, 20 C".to_owned()]);
        let shown = texts(&hud.widgets(&shopping, Some("pie"), "Pier: 400 m"));
        assert!(shown.contains(&"1 Bottle of water: $1.83".to_owned()));
        assert!(shown.contains(&"$248.17".to_owned()));
        // The list of what is found has the words that are typed at its head already.
        assert!(!shown.contains(&"Find: pie_".to_owned()));
        let strolling = PlayerStatus {
            panel: Vec::new(),
            ..shopping.clone()
        };
        let shown = texts(&hud.widgets(&strolling, Some("pie"), "Pier: 400 m"));
        assert!(shown.contains(&"Find: pie_".to_owned()));
        assert!(!shown.contains(&"Pier: 400 m".to_owned()));
        let shown = texts(&hud.widgets(&shopping, None, "Pier: 400 m"));
        assert!(shown.contains(&"Pier: 400 m".to_owned()));

        // Free play shows no task; waiting says so.
        let waiting = PlayerStatus {
            activity: PlayerActivity::Waiting,
            scenario_title: "Free play".to_owned(),
            ..PlayerStatus::default()
        };
        let widgets = hud.widgets(&waiting, None, "");
        assert!(widgets.iter().any(|placed| matches!(&placed.widget,
            Widget::Text { text, .. } if text.starts_with("Loading"))));
        assert!(!widgets.iter().any(|placed| matches!(&placed.widget,
            Widget::Text { text, .. } if text.contains("Free play"))));
    }

    #[test]
    fn in_a_small_window_nothing_lies_over_the_map_or_the_credits() {
        let scale = 0.75;
        let (wide_px, high_px) = (480.0, 270.0);
        let mut hud = Hud::new();
        let before = hud.map_mut().revision;
        hud.fit(scale, u32::MAX);
        hud.set_crowded(true);
        assert!(hud.map_is_due());
        assert_ne!(hud.map_mut().revision, before);
        let status = PlayerStatus {
            activity: PlayerActivity::OnFoot,
            prompt: "Press E to kick it, or C with E to lift it".to_owned(),
            ..PlayerStatus::default()
        };
        let mut widgets = hud.widgets(&status, None, "");
        widgets.extend(Hud::voice_widget(false, "", &["Ada".to_owned()]));
        Hud::enlarge(&mut widgets, scale);
        let credits_px = 48.0;
        Hud::clear_credits(&mut widgets, credits_px, scale);
        Hud::break_lines(&mut widgets, (wide_px, high_px));
        let map = widgets
            .iter()
            .find_map(|placed| match placed.widget {
                Widget::Image {
                    width_px,
                    height_px,
                    ..
                } => Some([
                    placed.offset_px[0] + width_px as f32,
                    placed.offset_px[1] + height_px as f32,
                ]),
                _ => None,
            })
            .unwrap();
        let speed = widgets
            .iter()
            .find(|placed| matches!(&placed.widget, Widget::Text { text, .. } if text == "0.0 m/s"))
            .unwrap();
        let map_top_px = HIGH_MAP_TOP_PX * scale;
        let speed_px = speed.offset_px[1];
        assert!(
            speed_px + TEXT_PX * scale * LINE_SHARE <= map_top_px,
            "{speed:?}"
        );
        assert!(speed_px >= TASK_ENDS_PX * scale, "{speed:?}");
        for placed in &widgets {
            let from_px = match placed.anchor {
                Anchor::BottomCenter => wide_px / 2.0 + placed.offset_px[0],
                Anchor::BottomLeft => placed.offset_px[0],
                _ => continue,
            };
            assert!(placed.offset_px[1] <= -credits_px, "{placed:?}");
            let tall_px = match placed.widget {
                Widget::Text { size_px, .. } => size_px * 1.2,
                _ => 20.0,
            };
            let top_px = high_px + placed.offset_px[1] - tall_px;
            assert!(from_px > map[0] || top_px > map[1], "{map:?} {placed:?}");
        }
        // There is room in a usual window as it is.
        let mut usual = hud.widgets(&status, None, "");
        let as_it_was = usual.clone();
        Hud::clear_credits(&mut usual, 34.0, 1.0);
        usual.sort_by_key(|placed| format!("{placed:?}"));
        let mut as_it_was = as_it_was;
        as_it_was.sort_by_key(|placed| format!("{placed:?}"));
        Hud::break_lines(&mut usual, (1280.0, 720.0));
        usual.sort_by_key(|placed| format!("{placed:?}"));
        assert_eq!(usual, as_it_was);
    }

    #[test]
    fn a_long_place_name_at_the_right_is_written_smaller_in_a_narrow_window() {
        let size_px = 14.0;
        let mut widgets = [PlacedWidget {
            anchor: Anchor::TopRight,
            offset_px: [-MARGIN_PX, MARGIN_PX],
            widget: Widget::Text {
                text: "Los Angeles, California, United States of America   33.9 N".to_owned(),
                size_px,
                color: WHITE,
            },
        }];
        Hud::fit_lines(&mut widgets, (390.0, 720.0));
        let Widget::Text { text, size_px, .. } = &widgets[0].widget else {
            panic!("{widgets:?}");
        };
        assert!(text_width_px(text, *size_px) <= 390.0 - 2.0 * MARGIN_PX + 0.1);
    }

    #[test]
    fn beside_the_buttons_of_a_touch_screen_nothing_lies_under_them() {
        let mut hud = Hud::new();
        hud.set_crowded(true);
        let status = PlayerStatus {
            activity: PlayerActivity::OnFoot,
            prompt: "A cat. It may be yours for a pet treat, and it would come along".to_owned(),
            injuries: [200, 0, 0, 0],
            ..PlayerStatus::default()
        };
        // Phones held both ways, and a tablet.
        for (wide_px, high_px) in [
            (844.0, 390.0),
            (667.0, 375.0),
            (390.0, 844.0),
            (820.0, 1180.0),
        ] {
            let corner = |left: f32, up: f32, radius: f32| {
                let (x, y) = (wide_px - left, high_px - 45.0 - up);
                [x - radius, y - radius, x + radius, y + radius]
            };
            let buttons = [
                corner(68.0, 68.0, 40.0),
                corner(66.0, 160.0, 32.0),
                corner(236.0, 52.0, 28.0),
                corner(222.0, 126.0, 28.0),
            ];
            let mut widgets = hud.widgets(&status, None, "");
            let words = |widgets: &[PlacedWidget]| {
                let mut lines: Vec<(f32, String)> = widgets
                    .iter()
                    .filter(|placed| placed.anchor == Anchor::BottomCenter)
                    .filter_map(|placed| match &placed.widget {
                        Widget::Text { text, .. } => Some((placed.offset_px[1], text.clone())),
                        _ => None,
                    })
                    .collect();
                lines.sort_by(|a, b| a.0.total_cmp(&b.0));
                let lines: Vec<String> = lines.into_iter().map(|(_, text)| text).collect();
                lines.join(" ")
            };
            let said = words(&widgets);
            Hud::clear_buttons(&mut widgets, &buttons, (wide_px, high_px), 1.0);
            assert_eq!(words(&widgets), said, "no word is lost or out of order");
            for placed in &widgets {
                let long_px = match &placed.widget {
                    _ if placed.anchor != Anchor::BottomCenter => continue,
                    Widget::Text { text, size_px, .. } => text_width_px(text, *size_px),
                    _ => BAR_WIDE_PX,
                };
                let left_px = wide_px * 0.5 + placed.offset_px[0];
                let bottom_px = high_px + placed.offset_px[1];
                assert!(left_px >= 0.0 && left_px + long_px <= wide_px, "{placed:?}");
                for [left, top, right, bottom] in buttons {
                    let is_beside = left_px + long_px <= left || left_px >= right;
                    let is_above = bottom_px <= top || bottom_px - TEXT_PX >= bottom;
                    assert!(is_beside || is_above, "{wide_px} {placed:?}");
                }
            }
        }
    }

    /// The buttons at the top of a phone held upright, in two rows of three, and the four of
    /// whoever drives over credits that reach 94 pixels up.
    fn upright_buttons((wide_px, high_px): (f32, f32)) -> Vec<[f32; 4]> {
        let round = |x: f32, y: f32, radius: f32| [x - radius, y - radius, x + radius, y + radius];
        let mut buttons: Vec<[f32; 4]> = (0..6)
            .map(|at| {
                let (across, down) = ((at % 3) as f32, (at / 3) as f32);
                round(wide_px - 40.0 - 60.0 * across, 104.0 + 60.0 * down, 25.0)
            })
            .collect();
        for (left, up, radius) in [
            (68.0, 68.0, 40.0),
            (160.0, 56.0, 34.0),
            (66.0, 160.0, 32.0),
            (146.0, 136.0, 30.0),
        ] {
            buttons.push(round(wide_px - left, high_px - 94.0 - up, radius));
        }
        buttons
    }

    #[test]
    fn on_a_small_phone_held_upright_nothing_lies_under_the_buttons() {
        let window_px = (375.0, 630.0);
        let mut buttons = upright_buttons(window_px);
        buttons.push([310.0, 199.0, 360.0, 249.0]);
        let sea = "Go down to the sea and swim";
        let practice = "Try what you like: nothing here counts. Leave by the menu, under Things \
                        to do. 0 of 7 done. Drive the car for 300 metres.";
        for (activity, prompt, title, task) in [
            (PlayerActivity::Driving, "Press E to get out", "", sea),
            (PlayerActivity::Driving, "", "The practice field", practice),
            (PlayerActivity::OnFoot, "", "The practice field", practice),
            (
                PlayerActivity::OnFoot,
                "Press E to kick it, or C with E to lift it",
                "",
                sea,
            ),
            (
                PlayerActivity::Helicopter,
                "Dip the bucket in water. Press F to wind it in",
                "",
                sea,
            ),
            (
                PlayerActivity::Swimming,
                "A rip current pulls you out. Swim along the shore to leave it",
                "",
                sea,
            ),
            (
                PlayerActivity::Driving,
                "Press E to get out",
                "First steps",
                sea,
            ),
        ] {
            let mut hud = Hud::new();
            hud.set_crowded(true);
            hud.fit(1.0, MAP_UPRIGHT_PX);
            let status = PlayerStatus {
                activity,
                prompt: prompt.to_owned(),
                fuel: 1.0,
                gear: 1,
                scenario_title: title.to_owned(),
                scenario_text: task.to_owned(),
                ..PlayerStatus::default()
            };
            let mut widgets = hud.widgets(&status, None, "");
            let dial = "Radio: off   (Radio turns the dial)";
            widgets.push(PlacedWidget {
                anchor: Anchor::TopRight,
                offset_px: [-MARGIN_PX, 102.0],
                widget: Widget::Text {
                    text: dial.to_owned(),
                    size_px: TEXT_PX,
                    color: WHITE,
                },
            });
            if title == "The practice field" {
                widgets.push(Hud::told("Driving. Go and brake: Go and Brake".to_owned()));
            }
            Hud::clear_credits(&mut widgets, 94.0, 1.0);
            Hud::fit_phone(&mut widgets, window_px.0, false);
            hud.fit_task(&mut widgets, window_px.0, 1.0, 0, &buttons);
            Hud::fit_lines(&mut widgets, window_px);
            Hud::clear_left(&mut widgets, &buttons, false);
            Hud::clear_task(&mut widgets, window_px.0);
            Hud::clear_top_buttons(&mut widgets, &buttons, window_px.0);
            Hud::clear_buttons(&mut widgets, &buttons, window_px, 1.0);
            for placed in &widgets {
                let Widget::Text { text, size_px, .. } = &placed.widget else {
                    continue;
                };
                let long_px = block_width_px(text, *size_px);
                let tall_px = size_px * LINE_SHARE * text.lines().count() as f32;
                let [x, y] = placed.offset_px;
                let (left, top) = match placed.anchor {
                    Anchor::TopLeft => (x, y),
                    Anchor::TopCenter => (window_px.0 * 0.5 + x, y),
                    Anchor::TopRight => (window_px.0 + x - long_px, y),
                    Anchor::BottomCenter => (window_px.0 * 0.5 + x, window_px.1 + y - tall_px),
                    _ => continue,
                };
                assert!(left >= 0.0 && left + long_px <= window_px.0, "{placed:?}");
                for [from, high, to, low] in &buttons {
                    let meets = left + 2.0 < *to
                        && *from < left + long_px - 2.0
                        && top + 2.0 < *low
                        && *high < top + tall_px - 2.0;
                    assert!(!meets, "{activity:?} {placed:?}");
                }
            }
        }
    }

    #[test]
    fn a_phone_held_upright_tells_the_time_alone_beside_a_task() {
        let clock = |wide_px: f32, title: &str| {
            let status = PlayerStatus {
                scenario_title: title.to_owned(),
                scenario_text: "Go down to the sea and swim".to_owned(),
                ..PlayerStatus::default()
            };
            let mut widgets = Hud::new().widgets(&status, None, "");
            widgets.push(Hud::sky_line(&status, 0.0));
            Hud::fit_phone(&mut widgets, wide_px, false);
            let is_it = |placed: &PlacedWidget| match &placed.widget {
                Widget::Text { text, .. } if text.starts_with("00:00") => Some(text.clone()),
                _ => None,
            };
            widgets.iter().find_map(is_it).unwrap()
        };
        assert_eq!(clock(375.0, "First steps"), "00:00");
        assert!(clock(844.0, "First steps").len() > 5);
        assert!(clock(375.0, "").len() > 5);
    }

    #[test]
    fn a_number_keeps_its_unit() {
        for room_px in [60.0, 90.0, 130.0, 180.0, 240.0] {
            let lines = broken_to("The seats go up in 27 s. Press E", room_px, 20.0);
            assert_eq!(lines.join(" "), "The seats go up in 27 s. Press E");
            assert!(lines.iter().any(|line| line.contains("27 s.")), "{lines:?}");
        }
        assert_eq!(broken_to("At 5 stations", 1.0, 20.0).len(), 3);
    }

    #[test]
    fn on_a_phone_how_a_vehicle_goes_lies_over_nothing() {
        let mut hud = Hud::new();
        hud.set_crowded(true);
        for steps in [0, 5] {
            let status = PlayerStatus {
                activity: PlayerActivity::Driving,
                engine_rpm: 3_858.0,
                gear: 2,
                fuel: 1.0,
                vehicle_damage: 0.4,
                scenario_title: "Pier run".to_owned(),
                scenario_text: "Drive to the pier".to_owned(),
                scenario_step: (u16::from(steps > 0), steps),
                ..PlayerStatus::default()
            };
            let mut widgets = hud.widgets(&status, None, "To the pier");
            Hud::break_lines(&mut widgets, (640.0, 360.0));
            let is_speed = |placed: &&PlacedWidget| matches!(&placed.widget, Widget::Text { text, .. } if text.contains("km/h"));
            let from_px = widgets.iter().find(is_speed).unwrap().offset_px[1];
            let to_px = from_px + TEXT_PX * LINE_SHARE;
            for placed in widgets.iter().filter(|placed| !is_speed(placed)) {
                let y = placed.offset_px[1];
                let tall_px = match &placed.widget {
                    Widget::Text { size_px, .. } => size_px * LINE_SHARE,
                    Widget::Image { height_px, .. } => *height_px as f32,
                    Widget::Progress { .. } => size_of_bar_px(1.0),
                    _ => 0.0,
                };
                let top_px = match placed.anchor {
                    Anchor::TopLeft | Anchor::TopCenter => y,
                    Anchor::BottomCenter => 360.0 + y - tall_px,
                    _ => continue,
                };
                assert!(
                    top_px + tall_px <= from_px + 0.5 || top_px >= to_px,
                    "{placed:?}"
                );
            }
        }
    }

    #[test]
    fn a_long_prompt_is_shown_a_sentence_to_a_line() {
        assert!(prompt_lines("").is_empty());
        assert_eq!(prompt_lines("Press E to drive"), ["Press E to drive"]);
        assert_eq!(
            prompt_lines(
                "You knocked someone down. Fine: $75.00. Once more, and the police will come."
            ),
            [
                "You knocked someone down.",
                "Fine: $75.00.",
                "Once more, and the police will come."
            ]
        );
    }

    #[test]
    fn a_game_s_prompt_leaves_the_game_in_sight_on_a_phone() {
        let prompt =
            "Time left: 29 s. Points: 0. Walk to choose a hole. Tap Play to strike the gopher";
        assert_eq!(prompt_lines(prompt).len(), 4);
        assert_eq!(
            packed(prompt_lines(prompt)),
            [
                "Time left: 29 s. Points: 0.",
                "Walk to choose a hole.",
                "Tap Play to strike the gopher"
            ]
        );
        let short = "Time left: 29 s. Points: 0. Walk to choose a hole. Tap Play to strike";
        assert_eq!(packed(prompt_lines(short)).len(), 2);
    }

    #[test]
    fn the_map_stands_over_the_bars_where_a_phone_is_held_upright() {
        let status = PlayerStatus {
            activity: PlayerActivity::OnFoot,
            ..PlayerStatus::default()
        };
        let usual = Hud::new().widgets(&status, None, "");
        let map = |widgets: &[PlacedWidget]| {
            let is_it = |placed: &&PlacedWidget| matches!(placed.widget, Widget::Image { .. });
            widgets.iter().find(is_it).unwrap().offset_px[1]
        };
        let speed = |widgets: &[PlacedWidget]| {
            let is_it = |placed: &&PlacedWidget| matches!(&placed.widget, Widget::Text { text, .. } if text.contains("m/s"));
            widgets.iter().find(is_it).unwrap().offset_px[1]
        };
        let fitted = |wide_px| {
            let mut widgets = usual.clone();
            Hud::clear_bars(&mut widgets, wide_px, 1.0);
            widgets
        };
        assert_eq!(fitted(1280.0), usual);
        let narrow = fitted(390.0);
        assert!(
            map(&narrow) < -64.0 - size_of_bar_px(1.0),
            "{}",
            map(&narrow)
        );
        let over_px = map(&usual) - speed(&usual);
        assert!((map(&narrow) - speed(&narrow) - over_px).abs() < 0.01);
    }

    #[test]
    fn a_long_list_fits_a_phone_and_is_found_where_it_is_drawn() {
        let mut hud = Hud::new();
        hud.set_crowded(true);
        for count in [4, LINES_FIT, 12] {
            let lines: Vec<String> = (0..count).map(|line| format!("{line} Pie")).collect();
            let drawn = hud.list_widgets(&lines);
            let bottom_px = drawn[count - 1].offset_px[1] + PANEL_LINE_PX;
            assert!(bottom_px <= 360.0, "{bottom_px}");
            for (line, placed) in drawn.iter().enumerate() {
                let middle_px = panel_line_middle_px(line, count);
                assert_eq!(panel_line_at_px(middle_px, true, count), Some(line));
                assert!((middle_px - placed.offset_px[1] - 13.0).abs() < 0.1);
            }
            // The news is not written over it.
            let status = PlayerStatus {
                panel: lines,
                ..PlayerStatus::default()
            };
            let mut told = hud.widgets(&status, None, "To the pier").into_iter();
            let is_told = |placed: PlacedWidget| matches!(placed.widget, Widget::Text { text, .. } if text == "To the pier");
            assert_eq!(told.any(is_told), count <= LINES_FIT);
        }
    }

    #[test]
    fn a_long_task_leaves_the_clock_alone_and_an_open_list_where_it_is() {
        let mut hud = Hud::new();
        hud.set_crowded(true);
        let list: Vec<String> = ["Shop", "Hats", "1 Red hat"].map(str::to_owned).into();
        for panel in [Vec::new(), list] {
            let status = PlayerStatus {
                activity: PlayerActivity::OnFoot,
                scenario_title: "Pier triathlon".to_owned(),
                scenario_text: "Swim round the end of the pier and come back to the beach by \
                    the steps. (240 m south-west)  0:52 of 6:30"
                    .to_owned(),
                scenario_step: (2, 5),
                panel: panel.clone(),
                ..PlayerStatus::default()
            };
            let list_open = !panel.is_empty();
            let mut widgets = hud.widgets(&status, None, "");
            widgets.push(Hud::sky_line(&status, 0.0));
            let before = widgets.clone();
            hud.fit_task(&mut widgets, 640.0, 1.0, status.panel.len(), &[]);
            let clock_from_px = 640.0 - MARGIN_PX - text_width_px("00:00  clear, 20 C", 16.0);
            let mut bottom_px = 0.0_f32;
            for placed in &widgets {
                if let (Anchor::TopLeft, Widget::Text { text, size_px, .. }) =
                    (placed.anchor, &placed.widget)
                    && placed.offset_px[1] < HIGH_PANEL_TOP_PX
                {
                    let right_px = placed.offset_px[0] + text_width_px(text, *size_px);
                    assert!(right_px < clock_from_px, "{text}");
                    bottom_px = bottom_px.max(placed.offset_px[1] + size_px);
                }
            }
            if list_open {
                assert!(bottom_px <= HIGH_PANEL_TOP_PX, "{bottom_px}");
                let hat = |widgets: &[PlacedWidget]| {
                    let is_it = |placed: &&PlacedWidget| matches!(&placed.widget, Widget::Text { text, .. } if text == "1 Red hat");
                    widgets.iter().find(is_it).cloned()
                };
                assert!(hat(&widgets).is_some());
                assert_eq!(hat(&widgets), hat(&before));
            } else {
                // The map went down by as much as the task grew.
                let map = |placed: &&PlacedWidget| matches!(placed.widget, Widget::Image { .. });
                let map_px = widgets.iter().find(map).unwrap().offset_px[1];
                assert!(map_px > HIGH_MAP_TOP_PX && map_px > bottom_px);
            }
        }
    }

    #[test]
    fn what_a_player_is_told_keeps_clear_of_the_time_of_day() {
        let clock = PlacedWidget {
            anchor: Anchor::TopRight,
            offset_px: [-200.0, 30.0],
            widget: Widget::Text {
                text: "12:39".to_owned(),
                size_px: 16.0,
                color: WHITE,
            },
        };
        let left_px = |wide_px: f32| {
            let words = "On foot. Walk: W A S D";
            let mut widgets = vec![clock.clone(), Hud::told(words.to_owned())];
            Hud::new().fit_task(&mut widgets, wide_px, 1.0, 0, &[]);
            let from_px = wide_px * 0.5 + widgets[1].offset_px[0];
            let ends_px = from_px + text_width_px(words, TEXT_PX);
            assert!(ends_px < wide_px - 200.0 - text_width_px("12:39", 16.0));
            from_px
        };
        assert!(left_px(560.0) >= MARGIN_PX);
        assert_eq!(left_px(1_280.0), 640.0);
    }

    #[test]
    fn what_a_player_is_told_stays_in_a_tiny_window_under_a_long_task() {
        let text = |anchor: Anchor, offset_px: [f32; 2], words: &str| PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text: words.to_owned(),
                size_px: 15.0,
                color: WHITE,
            },
        };
        let mut task = Vec::new();
        for line in 0..5 {
            let down_px = 10.0 + 20.0 * line as f32;
            let words = "look for a boat that lies";
            task.push(text(Anchor::TopLeft, [10.0, down_px], words));
        }
        for wide_px in [360.0, 420.0, 480.0, 560.0] {
            let mut widgets = task.clone();
            for down_px in [10.0, 38.0] {
                let words = "12:36  partly cloudy, 23 C";
                widgets.push(text(Anchor::TopRight, [-10.0, down_px], words));
            }
            let words = "Nothing called \"airport\" is near here";
            widgets.push(Hud::told(words.to_owned()));
            Hud::clear_task(&mut widgets, wide_px);
            let told = widgets.last().unwrap();
            let Widget::Text { text, size_px, .. } = &told.widget else {
                panic!("{told:?}");
            };
            let from_px = wide_px * 0.5 + told.offset_px[0];
            let ends_px = from_px + block_width_px(text, *size_px);
            assert!(
                from_px >= 0.0 && ends_px <= wide_px,
                "{wide_px}: {told:?} from {from_px} to {ends_px}"
            );
        }
    }

    #[test]
    fn what_a_player_is_told_goes_beside_the_money_in_a_phone_held_upright() {
        let at_right = |text: &str, y: f32| PlacedWidget {
            anchor: Anchor::TopRight,
            offset_px: [-MARGIN_PX, y],
            widget: Widget::Text {
                text: text.to_owned(),
                size_px: 16.0,
                color: WHITE,
            },
        };
        let words = "On foot. Walk: the stick. Jump or climb: Jump";
        for wide_px in [390.0, 500.0, 820.0] {
            let mut widgets = vec![
                at_right("$250.00", MARGIN_PX),
                at_right("12:36  partly cloudy, 23 C", MARGIN_PX + 28.0),
                Hud::told(words.to_owned()),
            ];
            Hud::fit_phone(&mut widgets, wide_px, false);
            Hud::clear_task(&mut widgets, wide_px);
            let boxes: Vec<[f32; 4]> = widgets
                .iter()
                .map(|placed| {
                    let Widget::Text { text, size_px, .. } = &placed.widget else {
                        panic!("all are words");
                    };
                    let long_px = block_width_px(text, *size_px);
                    let tall_px = size_px * LINE_SHARE * text.lines().count() as f32;
                    let [x, y] = placed.offset_px;
                    let from_px = match placed.anchor {
                        Anchor::TopRight => wide_px + x - long_px,
                        _ => wide_px * 0.5 + x,
                    };
                    [from_px, y, from_px + long_px, y + tall_px]
                })
                .collect();
            let told = boxes[2];
            assert!(told[0] >= 0.0, "{wide_px}: {told:?}");
            for other in &boxes[..2] {
                let is_clear = told[2] <= other[0] || told[3] <= other[1] || other[3] <= told[1];
                assert!(is_clear, "{wide_px}: {told:?} over {other:?}");
            }
        }
    }

    #[test]
    fn turned_round_twice_everything_is_where_it_was() {
        let hud = Hud::new();
        let status = PlayerStatus {
            activity: PlayerActivity::OnFoot,
            prompt: "Press E to drive".to_owned(),
            ..PlayerStatus::default()
        };
        let mut widgets = hud.widgets(&status, None, "Pier: 400 m");
        let usual = widgets.clone();
        Hud::mirror(&mut widgets, 0.0);
        let at = |widgets: &[PlacedWidget], anchor: Anchor| {
            widgets
                .iter()
                .filter(|placed| placed.anchor == anchor)
                .count()
        };
        assert_eq!(at(&usual, Anchor::TopRight), at(&widgets, Anchor::TopLeft));
        assert_eq!(
            at(&usual, Anchor::BottomRight),
            at(&widgets, Anchor::BottomLeft)
        );
        // The bars stay beside each other and change places.
        let bars: Vec<f32> = widgets
            .iter()
            .filter(|placed| matches!(placed.widget, Widget::Progress { .. }))
            .map(|placed| placed.offset_px[0])
            .collect();
        assert_eq!(bars, [20.0, -160.0]);
        Hud::mirror(&mut widgets, 0.0);
        for (placed, was) in widgets.iter().zip(&usual) {
            assert_eq!(placed.anchor, was.anchor);
            assert!((placed.offset_px[0] - was.offset_px[0]).abs() < 1e-3);
        }
    }

    /// How a colour looks to someone who lacks one of the three kinds of cone, from linear
    /// red, green and blue: G. M. Machado, M. M. Oliveira, L. A. F. Fernandes, "A
    /// Physiologically-based Model for Simulation of Color Vision Deficiency", 2009.
    const SEEN_WITHOUT: [[[f32; 3]; 3]; 4] = [
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [
            [0.152_286, 1.052_583, -0.204_868],
            [0.114_503, 0.786_281, 0.099_216],
            [-0.003_882, -0.048_116, 1.051_998],
        ],
        [
            [0.367_322, 0.860_646, -0.227_968],
            [0.280_085, 0.672_501, 0.047_413],
            [-0.011_820, 0.042_940, 0.968_881],
        ],
        [
            [1.255_528, -0.076_749, -0.178_779],
            [-0.078_411, 0.930_809, 0.147_602],
            [0.004_733, 0.691_367, 0.303_900],
        ],
    ];

    /// The closest that two of these colours look to each other, whoever looks: a distance
    /// in the CIELAB space, where 2 can just be seen side by side.
    fn closest(colors: &[[u8; 4]]) -> f32 {
        let linear = |byte: u8| {
            let share = f32::from(byte) / 255.0;
            if share <= 0.040_45 {
                share / 12.92
            } else {
                ((share + 0.055) / 1.055).powf(2.4)
            }
        };
        let lab = |[r, g, b]: [f32; 3]| {
            let f = |t: f32| {
                if t > 0.008_856 {
                    t.cbrt()
                } else {
                    7.787 * t + 16.0 / 116.0
                }
            };
            let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.950_47);
            let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
            let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.088_83);
            [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
        };
        let mut least = f32::MAX;
        for rows in SEEN_WITHOUT {
            let seen: Vec<[f32; 3]> = colors
                .iter()
                .map(|[r, g, b, _]| {
                    let color = [linear(*r), linear(*g), linear(*b)];
                    lab(rows.map(|row| {
                        let sum: f32 = row.iter().zip(color).map(|(a, b)| a * b).sum();
                        sum.clamp(0.0, 1.0)
                    }))
                })
                .collect();
            for (at, a) in seen.iter().enumerate() {
                for b in seen.iter().skip(at + 1) {
                    let far: f32 = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum();
                    least = least.min(far.sqrt());
                }
            }
        }
        least
    }

    #[test]
    fn the_easy_colours_of_the_map_are_told_apart_by_everyone() {
        let all = |palette: Palette| {
            [
                palette.land,
                palette.water,
                palette.road,
                palette.main_road,
                palette.path,
                palette.way,
                palette.mark,
            ]
        };
        assert!(closest(&all(Palette::EASY)) > 24.0);
        assert!(closest(&all(Palette::USUAL)) < 16.0);
    }

    #[test]
    fn what_is_told_goes_under_a_task_that_reaches_as_far() {
        let told_at_px = |task: &str| {
            let status = PlayerStatus {
                scenario_title: "Sprint".to_owned(),
                scenario_text: task.to_owned(),
                scenario_step: (1, 3),
                ..PlayerStatus::default()
            };
            let mut widgets = Hud::new().widgets(&status, None, "1.2 s behind your best run");
            Hud::clear_task(&mut widgets, 1280.0);
            let told = widgets
                .iter()
                .find(|placed| placed.anchor == Anchor::TopCenter);
            told.unwrap().offset_px[1]
        };
        let usual = told_at_px("Run.");
        assert_eq!(usual, Hud::told(String::new()).offset_px[1]);
        let under = told_at_px("On to the turn. (76 m north-west)  0:12 of 2:40, and on");
        assert!((20.0..60.0).contains(&(under - usual)), "{under}");
    }

    #[test]
    fn what_is_at_the_right_goes_under_a_long_line_from_the_left() {
        let line = |anchor, x, y, text: &str| PlacedWidget {
            anchor,
            offset_px: [x, y],
            widget: Widget::Text {
                text: text.to_owned(),
                size_px: 16.0,
                color: [1.0; 4],
            },
        };
        let radio_at_px = |wide_px: f32| {
            let mut widgets = [
                line(
                    Anchor::TopLeft,
                    14.0,
                    50.0,
                    "48 km/h  gear 2  3270 rpm  fuel 100%",
                ),
                line(
                    Anchor::TopRight,
                    -14.0,
                    56.0,
                    "Radio: off   (, and . turn the dial)",
                ),
            ];
            Hud::clear_task(&mut widgets, wide_px);
            widgets[1].offset_px[1]
        };
        assert_eq!(radio_at_px(1280.0), 56.0);
        assert!(radio_at_px(480.0) >= 50.0 + 16.0 * LINE_SHARE);
        // What is told goes under the task, and there makes way for the radio.
        let mut widgets = [
            line(Anchor::TopLeft, 14.0, 42.0, &"a long task ".repeat(8)),
            line(
                Anchor::TopRight,
                -14.0,
                64.0,
                "Radio: off   (, and . turn the dial)",
            ),
            Hud::told("Driving. Go and brake with W and S, steer with A and D.".to_owned()),
        ];
        Hud::clear_task(&mut widgets, 1280.0);
        let radio_from_px = 1280.0 - 14.0 - text_width_px(&"x".repeat(36), 16.0);
        let told_px = text_width_px(&"x".repeat(55), TEXT_PX);
        let [x, y] = widgets[2].offset_px;
        assert!(y > 42.0 + 16.0, "{y}");
        assert!(
            (widgets[1].offset_px[1] - y).abs() > 16.0 || 640.0 + x + told_px < radio_from_px,
            "{x}"
        );
    }

    #[test]
    fn what_the_radio_plays_goes_under_the_buttons_of_a_touch_screen() {
        // A row at the top, and the topmost for the thumb beside what goes under it.
        let mut buttons: Vec<[f32; 4]> = (0..6)
            .map(|at| 480.0 + 60.0 * at as f32)
            .map(|left| [left, 80.0, left + 48.0, 128.0])
            .collect();
        buttons.push([746.0, 138.0, 810.0, 200.0]);
        let line = |y: f32, text: &str| PlacedWidget {
            anchor: Anchor::TopRight,
            offset_px: [-MARGIN_PX, y],
            widget: Widget::Text {
                text: text.to_owned(),
                size_px: TEXT_PX,
                color: WHITE,
            },
        };
        let dial = "Radio: Dos Mareas, cumbia   (Radio turns the dial)";
        let mut widgets = [
            line(42.0, "13:00  clear"),
            line(98.0, dial),
            line(122.0, "[horn]"),
        ];
        Hud::clear_top_buttons(&mut widgets, &buttons, 844.0);
        assert_eq!(widgets[0].offset_px, [-MARGIN_PX, 42.0]);
        let spans: Vec<[f32; 4]> = (widgets.iter())
            .filter_map(|placed| match &placed.widget {
                Widget::Text { text, size_px, .. } => {
                    let right = 844.0 + placed.offset_px[0];
                    let high = size_px * LINE_SHARE * text.lines().count() as f32;
                    let [_, y] = placed.offset_px;
                    Some([right - block_width_px(text, *size_px), y, right, y + high])
                }
                _ => None,
            })
            .collect();
        let meets =
            |a: &[f32; 4], b: &[f32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
        for (at, span) in spans.iter().enumerate() {
            assert!(span[0] >= 0.0, "{span:?}");
            assert!(
                !buttons.iter().any(|button| meets(button, span)),
                "{span:?}"
            );
            assert!(
                !spans[at + 1..].iter().any(|other| meets(other, span)),
                "{span:?}"
            );
        }
    }

    #[test]
    fn what_is_told_ends_before_the_time_and_the_weather() {
        let status = PlayerStatus::default();
        let told_ends_px = |wide_px: f32| {
            let mut widgets = vec![
                Hud::sky_line(&status, 0.0),
                Hud::told("Game saved by itself".to_owned()),
            ];
            let Widget::Text { text, size_px, .. } = &mut widgets[0].widget else {
                panic!("the time is text");
            };
            *text = "12:36  partly cloudy, 22 C".to_owned();
            let weather_px = wide_px - MARGIN_PX - text_width_px(text, *size_px);
            Hud::clear_task(&mut widgets, wide_px);
            let from_px = wide_px * 0.5 + widgets[1].offset_px[0];
            let told_px = text_width_px("Game saved by itself", TEXT_PX);
            (from_px, from_px + told_px, weather_px)
        };
        for wide_px in [640.0, 740.0, 1280.0] {
            let (from_px, to_px, weather_px) = told_ends_px(wide_px);
            assert!(from_px >= MARGIN_PX && to_px < weather_px, "{wide_px}");
        }
        assert_eq!(told_ends_px(1280.0).0, 640.0);
    }
}
