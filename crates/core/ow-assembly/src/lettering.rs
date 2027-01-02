//! Words written in blocks, for signs.
//!
//! Each letter is drawn on a grid five squares wide and seven high, and
//! squares side by side are joined into one bar, so a word takes few
//! pieces.

use crate::Piece;
use ow_math::Vec3;

/// How many squares a letter is wide and high.
const WIDE: usize = 5;
const HIGH: usize = 7;
/// How many squares there are from the start of one letter to the next.
const STEP: usize = WIDE + 1;

/// The rows of a letter from the top, each with its leftmost square as the
/// highest of five bits. What is not a letter, a digit or a mark this
/// knows is left blank.
const fn rows(letter: char) -> [u8; HIGH] {
    match letter {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '-' => [0x00, 0x00, 0x00, 0x0E, 0x00, 0x00, 0x00],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        '&' => [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
        _ => [0; HIGH],
    }
}

/// How wide words are when their capitals are `height_m` high, in metres.
pub fn lettering_width_m(words: &str, height_m: f32) -> f32 {
    let squares = (words.chars().count() * STEP).saturating_sub(1);
    squares as f32 * height_m / HIGH as f32
}

/// Words in capitals `height_m` high and `depth_m` thick, read from in
/// front, which is the -Z side. Their middle is at the origin. Small
/// letters are written as capitals.
pub fn lettering(words: &str, height_m: f32, depth_m: f32, color: [f32; 4]) -> Vec<Piece> {
    let square = height_m / HIGH as f32;
    let left = lettering_width_m(words, height_m) * 0.5;
    let mut pieces = Vec::new();
    for (index, letter) in words.chars().enumerate() {
        for (down, row) in rows(letter.to_ascii_uppercase()).iter().enumerate() {
            let mut at = 0;
            while at < WIDE {
                let run = (at..WIDE)
                    .take_while(|column| row & (1 << (WIDE - 1 - column)) != 0)
                    .count();
                if run > 0 {
                    let middle = (index * STEP + at) as f32 + run as f32 * 0.5;
                    pieces.push(Piece::block(
                        // Whoever faces the front looks along +Z, with -X
                        // on their right.
                        Vec3::new(
                            left - middle * square,
                            (HIGH as f32 * 0.5 - down as f32 - 0.5) * square,
                            0.0,
                        ),
                        Vec3::new(run as f32 * square, square, depth_m),
                        color,
                    ));
                }
                at += run.max(1);
            }
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [1.0; 4];

    #[test]
    fn words_are_as_large_as_asked_and_centred() {
        let pieces = lettering("HE", 0.7, 0.05, WHITE);
        let edge = |way: f32| {
            pieces
                .iter()
                .map(|piece| way * piece.center.x + piece.size.x * 0.5)
                .fold(f32::MIN, f32::max)
        };
        let width = lettering_width_m("HE", 0.7);
        assert!((width - 1.1).abs() < 1e-5);
        assert!((edge(1.0) - width * 0.5).abs() < 1e-5);
        assert!((edge(-1.0) - width * 0.5).abs() < 1e-5);
        let top = pieces
            .iter()
            .map(|piece| piece.center.y)
            .fold(0.0, f32::max);
        assert!((top - 0.3).abs() < 1e-5);
    }

    #[test]
    fn they_read_from_the_front() {
        // An L has its upright on the left of whoever looks along +Z,
        // which is the +X side.
        let pieces = lettering("L", 0.7, 0.05, WHITE);
        assert!(pieces[0].center.x > 0.0);
        assert_eq!(pieces.len(), 7, "the foot is one bar");
    }

    #[test]
    fn a_blank_takes_room_and_no_pieces() {
        assert!(lettering(" ", 1.0, 0.1, WHITE).is_empty());
        assert!(lettering_width_m("A A", 1.0) > lettering_width_m("AA", 1.0));
        assert_eq!(lettering_width_m("", 1.0), 0.0);
    }
}
