//! What shops that close down, stand empty or open have in their windows: a sign that says
//! so, paper over the glass where nobody trades, and balloons where somebody has just begun.

use crate::display::FRAME_OUT_M;
use crate::lettering::letters;
use crate::letting::Stage;
use crate::mesh::{BuiltMesh, linear};
use crate::paint::PAINT_FROM_LEVEL;
use crate::ruin::clear_ruins;
use crate::shopfront::{AWNING_M, FRAME_M, Front, HEIGHT_M, OUT_M, each_front, is_broken};
use crate::tile::BuiltTile;
use ow_math::SeededRng;
use ow_props::Prop;

/// How far before the glass paper hangs, before the paper a sign, and before that its letters,
/// in metres.
const PAPER_M: f64 = 0.012;
const SIGN_M: f64 = 0.012;
const INK_M: f64 = 0.008;
/// The sheets of paper over a window: how wide each is in the middle, and how far one may hang
/// lower than another, in metres.
const SHEET_M: f64 = 0.62;
const UNEVEN_M: f64 = 0.05;
/// How wide a sign is at most and how high, in metres, and how much of it its letters may take.
const SIGN_WIDE_M: f64 = 1.5;
const LINE_M: f64 = 0.17;
const FILLS: f64 = 0.86;
/// How high over the floor the middle of a sign is, in metres.
const SIGN_UP_M: f64 = 1.6;
/// How many balloons there are at either end of an awning, how large one is beside a toy, and
/// how far apart they hang, in metres.
const BALLOONS: usize = 3;
const BALLOON_GROWS: f64 = 1.15;
const BALLOONS_APART_M: f64 = 0.2;
/// The flags along the edge of an awning: how wide each is and how deep it hangs, in metres.
const FLAG_M: (f64, f64) = (0.2, 0.2);

/// Paper, as sRGB.
const PAPERS: [[u8; 3]; 3] = [[176, 146, 104], [186, 158, 116], [166, 134, 94]];
const RED: [u8; 3] = [188, 28, 30];
const WHITE: [u8; 3] = [244, 242, 234];
const BLUE: [u8; 3] = [26, 62, 126];
const GREEN: [u8; 3] = [30, 110, 74];
const YELLOW: [u8; 3] = [240, 196, 52];
/// Balloons and flags, as sRGB.
const BRIGHT: [[u8; 3]; 5] = [RED, YELLOW, [44, 122, 190], [52, 150, 92], [236, 128, 54]];

/// What the notices of a shop say, two lines each, the color of the paper and that of the
/// letters.
type Signs = ([[&'static str; 2]; 2], [u8; 3], [u8; 3]);

/// What the sign in the left and in the right window of a shop says, a line below the other,
/// and the colours of the sign and of its letters. None trades as shops do.
fn signs(stage: Stage) -> Option<Signs> {
    Some(match stage {
        Stage::Trading => return None,
        Stage::ClosingDown => (
            [["CLOSING", "DOWN SALE"], ["ALL MUST GO", "HALF PRICE"]],
            RED,
            WHITE,
        ),
        Stage::Vacant => ([["FOR", "LEASE"], ["FOR", "LEASE"]], WHITE, BLUE),
        Stage::OpeningSoon => ([["OPENING", "SOON"], ["OPENING", "SOON"]], GREEN, WHITE),
        Stage::JustOpened => ([["NOW", "OPEN"], ["COME IN", "AND SEE"]], YELLOW, RED),
    })
}

/// A piece of a wall: from left to right, from low to high and how far out, in metres.
type Flat = ((f64, f64), (f64, f64), f64);

fn add_flat(mesh: &mut BuiltMesh, front: &Front<'_>, (across, up, out): Flat, color: [f32; 4]) {
    let corners = [
        front.at(across.0, up.0, out),
        front.at(across.1, up.0, out),
        front.at(across.1, up.1, out),
        front.at(across.0, up.1, out),
    ];
    mesh.quad(corners, color);
}

/// Hangs paper over the glass of a window, a sheet beside the other.
fn add_paper(mesh: &mut BuiltMesh, front: &Front<'_>, (from, to): (f64, f64), rng: &mut SeededRng) {
    let sheets = ((to - from) / SHEET_M).round().max(1.0);
    let wide = (to - from) / sheets;
    for sheet in 0..sheets as u32 {
        let left = from + wide * f64::from(sheet);
        let low = HEIGHT_M.0 + FRAME_M + rng.next_f64() * UNEVEN_M;
        let high = HEIGHT_M.1 - FRAME_M - rng.next_f64() * UNEVEN_M;
        let color = PAPERS[rng.index(PAPERS.len())];
        let flat = ((left, left + wide), (low, high), OUT_M.1 + PAPER_M);
        add_flat(mesh, front, flat, linear(color, 1.0));
    }
}

fn add_sign(
    mesh: &mut BuiltMesh,
    front: &Front<'_>,
    ((from, to), out): ((f64, f64), f64),
    (lines, board, ink): ([&str; 2], [u8; 3], [u8; 3]),
) {
    let wide = (to - from - 0.1).min(SIGN_WIDE_M);
    let middle = f64::midpoint(from, to);
    let step = LINE_M * 1.45;
    let high = step * 2.0 + LINE_M * 0.45;
    let across = (middle - wide * 0.5, middle + wide * 0.5);
    let up = (SIGN_UP_M - high * 0.5, SIGN_UP_M + high * 0.5);
    add_flat(mesh, front, (across, up, out), linear(board, 1.0));
    let foot = [up.1 - step, up.1 - step * 2.0];
    for (words, foot) in lines.into_iter().zip(foot) {
        for stroke in letters(words, LINE_M, wide * FILLS).0 {
            let at = |(right, over)| front.at(middle + right, foot + over, out + INK_M);
            mesh.quad(stroke.map(at), linear(ink, 1.0));
        }
    }
}

/// Hangs flags along the lower edge of an awning that goes so far to the left and to the right,
/// and balloons at both of its ends.
fn add_bunting(mesh: &mut BuiltMesh, front: &Front<'_>, [left, right]: [f64; 2]) {
    let (_, low, out, hangs) = AWNING_M;
    let (top, out) = (low - hangs, out - 0.02);
    let count = ((left + right) / FLAG_M.0).floor().max(1.0);
    let wide = (left + right) / count;
    for flag in 0..count as usize {
        let from = -left + wide * flag as f64;
        let color = linear(BRIGHT[flag % BRIGHT.len()], 1.0);
        let corner = |across: f64, up: f64| front.at(from + wide * across, up, out);
        let (a, b, tip) = (
            corner(0.05, top),
            corner(0.95, top),
            corner(0.5, top - FLAG_M.1),
        );
        // From the street and from the door.
        mesh.fan(&[tip, b, a], color);
        mesh.fan(&[tip, a, b], color);
    }
    for (end, side) in [(-left, -1.0), (right, 1.0)] {
        for number in 0..BALLOONS {
            let model = Prop::ToyBalloon.solid(linear(BRIGHT[number * 2 % BRIGHT.len()], 1.0));
            let aside = (number as f64 - 1.0) * BALLOONS_APART_M;
            let over = low + 0.08 + if number == 1 { 0.2 } else { 0.0 };
            mesh.model(&model, &|[x, y, z]| {
                let [x, y, z] = [x, y, z].map(|part| f64::from(part) * BALLOON_GROWS);
                front.at(end - side * 0.1 + aside + x, over + y, out - z)
            });
        }
    }
}

/// Adds what the shops of a tile that close down, stand empty or open have in their windows,
/// and on their awnings. Broken windows have nothing; `lost_walls` says which are, and which
/// walls are knocked in.
pub fn add_shop_notices(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let from_index = mesh.indices.len();
    each_front(tile, lost_walls, |building, site, places, fronts| {
        for (index, layout) in fronts {
            let Some(place) = places.get(*index) else {
                continue;
            };
            let stage = place.letting.stage;
            let Some((lines, board, ink)) = signs(stage) else {
                continue;
            };
            let front = layout.front(site);
            let mut rng = SeededRng::new(u64::from(place.seed) ^ 0x7061_7065);
            let whole = |side| *index != 0 || !is_broken(lost_walls(building), side);
            for (side, window) in layout.windows.into_iter().enumerate() {
                let Some((from, to)) = window.filter(|_| whole(side)) else {
                    continue;
                };
                let glass = (from + FRAME_M, to - FRAME_M);
                let out = if stage.trades() {
                    // Before the frame that the goods stand in.
                    FRAME_OUT_M + SIGN_M
                } else {
                    add_paper(mesh, &front, glass, &mut rng);
                    OUT_M.1 + PAPER_M + SIGN_M
                };
                add_sign(mesh, &front, (glass, out), (lines[side], board, ink));
            }
            if stage == Stage::JustOpened {
                add_bunting(mesh, &front, layout.reach_m());
            }
        }
    });
    mesh.bare_from_here();
    clear_ruins(mesh, from_index, tile, lost_walls);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{Wares, add_displays, add_shop_names};
    use ow_geo::Geodetic;
    use ow_math::Vec3;

    #[test]
    fn each_stage_shows_and_faces_the_street_and_trading_shows_nothing() {
        let mut tile = sample();
        let made = |tile: &BuiltTile| {
            let mut mesh = BuiltMesh::new(tile);
            add_shop_notices(&mut mesh, tile, &|_| 0);
            mesh
        };
        assert_eq!(made(&tile).triangle_count(), 0);
        for stage in &Stage::ALL[1..] {
            tile.places[0].letting.stage = *stage;
            let mesh = made(&tile);
            assert!(mesh.triangle_count() > 60, "{stage:?}");
            for position in &mesh.positions {
                let here = mesh.center + Vec3::from_array(*position).as_dvec3();
                let at = Geodetic::from_ecef(here);
                let out_m = (34.0086 - at.latitude_rad.to_degrees()) * 110_900.0;
                assert!((0.0..1.5).contains(&out_m), "{stage:?}: {out_m}");
            }
            // Where nobody trades there are neither goods nor, if it is to let, a name.
            let mut goods = BuiltMesh::new(&tile);
            add_displays(&mut goods, &tile, &|_| 0, &|_| (Wares::General, false));
            assert_eq!(goods.triangle_count() > 0, stage.trades(), "{stage:?}");
            let mut name = BuiltMesh::new(&tile);
            add_shop_names(&mut name, &tile, &|_| 0, &|_| Some("Old Gull".to_owned()));
            assert_eq!(name.triangle_count() > 0, *stage != Stage::Vacant);
        }
    }
}
