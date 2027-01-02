//! Letters as strokes, for the names on awnings and on the signs of streets.
//!
//! No letter is taken from anybody's typeface: each is a few straight strokes on a grid.

use crate::hall::add_hall_signs;
use crate::letting::Stage;
use crate::mesh::{BuiltMesh, linear};
use crate::paint::PAINT_FROM_LEVEL;
use crate::ruin::clear_ruins;
use crate::shopfront::{AWNING_M, Front, cloth_of, each_front};
use crate::tile::{BuiltTile, Place};
use ow_math::length_2d;

/// The height of a capital letter on the grid it is drawn on.
const HIGH: f64 = 12.0;
/// The gap between two letters and the width of a space on that grid.
const GAP: f64 = 3.4;
const SPACE: f64 = 4.0;
/// Half the width of a stroke on that grid.
const HALF_STROKE: f64 = 0.95;
/// The height of the letters on an awning, how much of the cloth's width a name may take, and
/// how far above the cloth's lower edge the letters stand, in metres and as a share.
const LETTER_M: f64 = 0.19;
const FILLS: f64 = 0.92;
const ABOVE_EDGE_M: f64 = 0.075;
/// How far before the cloth they are painted, in metres.
const PAINT_OUT_M: f64 = 0.012;
/// Light letters and dark ones, as sRGB, and the brightness of the cloth, 0 to 1, from which on
/// they are dark.
const LIGHT: [u8; 3] = [246, 240, 222];
const DARK: [u8; 3] = [44, 34, 30];
const DARK_FROM: f64 = 0.55;

/// A letter without its accent, in the languages that names here are written in.
fn plain(letter: char) -> char {
    match letter {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' => 'A',
        'ç' | 'Ç' => 'C',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ñ' | 'Ñ' => 'N',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' => 'O',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        '‘' | '’' | '`' => '\'',
        '–' | '—' => '-',
        _ => letter.to_ascii_uppercase(),
    }
}

/// The strokes of a letter: runs of places on the grid, each two hexadecimal digits, across
/// and up, with a bar between one run and the next. A letter that is not known has none.
fn strokes(letter: char) -> &'static str {
    match plain(letter) {
        'A' => "004c80|1474",
        'B' => "000c6c8a8866066684826000",
        'C' => "8a6c2c0a02206082",
        'D' => "000c5c89835000",
        'E' => "8c0c0080|0666",
        'F' => "8c0c00|0666",
        'G' => "8a6c2c0a022060828656",
        'H' => "000c|808c|0686",
        'I' => "000c",
        'J' => "022040626c",
        'K' => "000c|8c0680",
        'L' => "0c0070",
        'M' => "000c458c80",
        'N' => "000c808c",
        'O' | '0' => "20020a2c6c8a826020",
        'P' => "000c6c8a886606",
        'Q' => "20020a2c6c8a826020|5380",
        'R' => "000c6c8a886606|4680",
        'S' => "8a6c2c0a0826668482602002",
        'T' => "0c8c|4c40",
        'U' => "0c022060828c",
        'V' => "0c408c",
        'W' => "0c2049608c",
        'X' => "008c|0c80",
        'Y' => "0c468c|4640",
        'Z' => "0c8c0080",
        '1' => "093c30",
        '2' => "0a2c6c8a880080",
        '3' => "0a2c6c8a886636|668482602002",
        '4' => "606c0383",
        '5' => "8c0c07678582602002",
        '6' => "8a6c2c0a02206082846606",
        '7' => "0c8c30",
        '8' => "26080a2c6c8a88662604022060828466",
        '9' => "022060828a6c2c0a082686",
        '&' => "800a2c4c6a0402204084",
        '\'' => "0c09",
        '.' => "0001",
        '-' => "0656",
        _ => "",
    }
}

/// A place on the grid: how far across and how far up.
type At = (f64, f64);

/// The runs of a letter as places, and how wide it is.
fn runs(letter: char) -> (Vec<Vec<At>>, f64) {
    let mut wide = 0.0_f64;
    let runs = strokes(letter)
        .split('|')
        .map(|run| {
            let digits: Vec<f64> = run
                .chars()
                .filter_map(|digit| digit.to_digit(16))
                .map(f64::from)
                .collect();
            let places = digits.as_chunks::<2>().0;
            wide = places
                .iter()
                .fold(wide, |wide, [across, _]| wide.max(*across));
            places.iter().map(|[across, up]| (*across, *up)).collect()
        })
        .filter(|run: &Vec<At>| run.len() > 1)
        .collect();
    (runs, wide)
}

/// The strokes of a line of words, from place to place, and how long the line is, both where
/// a capital letter is [`HIGH`] high.
fn line_of(words: &str) -> (Vec<[At; 2]>, f64) {
    let mut found = Vec::new();
    let mut along = 0.0;
    for letter in words.trim().chars() {
        let (runs, wide) = runs(letter);
        if runs.is_empty() {
            along += SPACE;
            continue;
        }
        for run in &runs {
            found.extend(run.windows(2).filter_map(|pair| match pair {
                [a, b] => Some([(a.0 + along, a.1), (b.0 + along, b.1)]),
                _ => None,
            }));
        }
        along += wide + GAP;
    }
    (found, (along - GAP).max(0.0))
}

/// The strokes of a line of words for a sign: see `letters`. Each stroke is four corners, by how
/// many metres to the right of the line's middle and over its foot they are.
pub fn sign_letters(words: &str, high_m: f64, room_m: f64) -> (Vec<[(f64, f64); 4]>, f64) {
    letters(words, high_m, room_m)
}

/// The strokes of a line of words as four corners each, anticlockwise, in metres to the right
/// of the line's middle and over its foot, and how long the line is, for capital letters
/// `high_m` metres high, or lower where the words would be longer than `room_m`.
pub(crate) fn letters(words: &str, high_m: f64, room_m: f64) -> (Vec<[At; 4]>, f64) {
    let (strokes, long) = line_of(words);
    if long <= 0.0 {
        return (Vec::new(), 0.0);
    }
    let unit_m = (high_m / HIGH).min(room_m / long);
    let from_m = -long * unit_m * 0.5;
    let foot_m = (high_m - unit_m * HIGH) * 0.5;
    let quad = |[a, b]: [At; 2]| {
        let length = length_2d(b.0 - a.0, b.1 - a.1);
        if length <= 0.0 {
            return None;
        }
        // Along the stroke and to its left, half a stroke each.
        let way = (
            (b.0 - a.0) / length * HALF_STROKE,
            (b.1 - a.1) / length * HALF_STROKE,
        );
        let corner = |at: At, along: f64, aside: f64| {
            let across = at.0 + way.0 * along - way.1 * aside;
            let up = at.1 + way.1 * along + way.0 * aside;
            (from_m + across * unit_m, foot_m + up * unit_m)
        };
        Some([
            corner(a, -1.0, -1.0),
            corner(b, 1.0, -1.0),
            corner(b, 1.0, 1.0),
            corner(a, -1.0, 1.0),
        ])
    };
    let quads = strokes.into_iter().filter_map(quad).collect();
    (quads, long * unit_m)
}

/// Adds words to the face of an awning, in the middle of it.
fn add_words(
    mesh: &mut BuiltMesh,
    front: &Front<'_>,
    [left, right]: [f64; 2],
    words: &str,
    color: [f32; 4],
) {
    let (_, low, out, hangs) = AWNING_M;
    let middle_m = (right - left) * 0.5;
    let foot_m = low - hangs + ABOVE_EDGE_M;
    for stroke in letters(words, LETTER_M, (right + left) * FILLS).0 {
        let corners =
            stroke.map(|(across, up)| front.at(middle_m + across, foot_m + up, out + PAINT_OUT_M));
        mesh.quad(corners, color);
    }
}

/// Adds the names of the shops in a tile, painted along the fronts of their awnings, and of its
/// halls, on a sign over their doors. `name`
/// says what a place is called; `lost_walls` names the walls that are knocked in.
pub fn add_shop_names(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    name: &dyn Fn(&Place) -> Option<String>,
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let from_index = mesh.indices.len();
    each_front(tile, lost_walls, |_, site, places, fronts| {
        for (index, layout) in fronts {
            // Whoever had an empty one took the name along.
            let is_let = |place: &&&Place| place.letting.stage != Stage::Vacant;
            let Some(place) = places.get(*index).filter(is_let) else {
                continue;
            };
            let Some(words) = name(place) else { continue };
            let [red, green, blue] = cloth_of(place).map(f64::from);
            let bright = (0.3 * red + 0.6 * green + 0.1 * blue) / 255.0;
            let color = if bright < DARK_FROM { LIGHT } else { DARK };
            add_words(
                mesh,
                &layout.front(site),
                layout.reach_m(),
                &words,
                linear(color, 1.0),
            );
        }
    });
    add_hall_signs(mesh, tile, lost_walls, name);
    mesh.bare_from_here();
    clear_ruins(mesh, from_index, tile, lost_walls);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_geo::Geodetic;
    use ow_math::Vec3;

    #[test]
    fn a_letter_with_an_accent_is_drawn_without_it() {
        assert_eq!(line_of("Café Señor’s"), line_of("CAFE SENOR'S"));
    }

    #[test]
    fn every_letter_and_digit_has_strokes_within_its_grid() {
        for letter in ('A'..='Z').chain('0'..='9').chain(['&', '\'', '.', '-']) {
            let (runs, wide) = runs(letter);
            assert!(!runs.is_empty(), "{letter}");
            assert!(wide <= 8.0, "{letter} is {wide} wide");
            for (across, up) in runs.into_iter().flatten() {
                assert!(across <= 8.0 && up <= HIGH, "{letter}: {across} {up}");
            }
        }
        let (small, _) = line_of("Ace");
        assert_eq!(small, line_of("ACE").0);
        assert!(line_of("a a").1 > line_of("aa").1);
        assert_eq!(line_of("  ").0.len(), 0);
    }

    #[test]
    fn a_name_lies_on_the_cloth_and_faces_the_street() {
        let tile = sample();
        let mut mesh = BuiltMesh::new(&tile);
        add_shop_names(&mut mesh, &tile, &|_| 0, &|_| {
            Some("The Very Long Name of a Small Shop & Sons".to_owned())
        });
        assert!(mesh.triangle_count() > 100);
        for (position, normal) in mesh.positions.iter().zip(&mesh.normals) {
            let here = mesh.center + Vec3::from_array(*position).as_dvec3();
            let at = Geodetic::from_ecef(here);
            let north_m = (at.latitude_rad.to_degrees() - 34.0086) * 110_900.0;
            assert!((north_m + AWNING_M.2).abs() < 0.08, "{north_m}");
            let ahead = Geodetic::from_ecef(here + Vec3::from_array(*normal).as_dvec3());
            assert!(ahead.latitude_rad < at.latitude_rad);
        }
        let mut none = BuiltMesh::new(&tile);
        add_shop_names(&mut none, &tile, &|_| 0, &|_| None);
        assert_eq!(none.triangle_count(), 0);
    }
}
