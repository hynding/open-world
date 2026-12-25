//! The ground between the plants, as it looks through the year.
//!
//! Pictures of the land from above are of one day: here one at the end of
//! the dry season, when the grass on the hills is straw. After rain that
//! same ground is green.

use crate::Growth;
use ow_math::lerp;

/// The bytes of a pixel: red, green, blue and one more.
const PIXEL_BYTES: usize = 4;
/// The most of its own colour that ground under fresh grass loses.
const MOST_COVERED: f64 = 0.72;
/// The colour of fresh grass in the light, against its brightness.
const FRESH: [f64; 3] = [0.82, 1.12, 0.48];
/// How much darker grass is than the bare ground it covers.
const SHADE: f64 = 0.86;
/// Ground with less colour than this, as a share of its brightest channel,
/// is a street, a roof or rock, and with this much more is all earth.
const EARTHY: [f64; 2] = [0.16, 0.3];
/// Ground with more colour than this is a tiled roof or a sports track.
const PAINTED: [f64; 2] = [0.58, 0.72];
/// Ground brighter than this is sand.
const SANDY: [f64; 2] = [0.62, 0.76];
/// Where between red and yellow the colour of dry ground lies: from red, 0,
/// to yellow, 1.
const RED: [f64; 2] = [0.25, 0.42];

/// 0 below a span of values, 1 above it and a straight line between.
fn ramp(value: f64, [from, to]: [f64; 2]) -> f64 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

/// How much a colour, its channels from 0 to 1, looks like dry earth or
/// straw, 0 to 1.
fn dry_share([red, green, blue]: [f64; 3]) -> f64 {
    let (brightest, spread) = (red.max(green), red - blue);
    if spread <= 0.0 || green < blue {
        return 0.0;
    }
    let color = spread / brightest;
    let toward_yellow = (green - blue) / spread;
    ramp(color, EARTHY)
        * (1.0 - ramp(color, PAINTED))
        * (1.0 - ramp(brightest, SANDY))
        * ramp(toward_yellow, RED)
}

/// Colours a picture of the land taken in the dry season as the land looks
/// with this growth. `pixels` holds four bytes each: red, green, blue and
/// one that is left alone. Streets, roofs, sand and what was green already
/// stay as they are.
pub fn color_ground(pixels: &mut [u8], growth: Growth) {
    let fresh = growth.grass.clamp(0.0, 1.0) * MOST_COVERED;
    if fresh <= 0.0 {
        return;
    }
    for pixel in pixels.as_chunks_mut::<PIXEL_BYTES>().0 {
        let [red, green, blue, _] = pixel;
        let was = [*red, *green, *blue].map(|channel| f64::from(channel) / 255.0);
        let covered = dry_share(was) * fresh;
        if covered <= 0.0 {
            continue;
        }
        let bright = (0.3 * was[0] + 0.6 * was[1] + 0.1 * was[2]) * SHADE;
        for ((channel, was), grass) in [red, green, blue].into_iter().zip(was).zip(FRESH) {
            let now = lerp(was, bright * grass, covered);
            *channel = (now * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(color: [u8; 3], growth: Growth) -> [u8; 3] {
        let mut pixels = [color[0], color[1], color[2], 9];
        color_ground(&mut pixels, growth);
        assert_eq!(pixels[3], 9);
        [pixels[0], pixels[1], pixels[2]]
    }

    #[test]
    fn dry_hills_turn_green_and_the_town_and_the_sand_do_not() {
        let hill = after([140, 116, 84], Growth::SPRING);
        assert!(hill[1] > hill[0] && hill[1] > hill[2], "{hill:?}");
        for stays in [
            [128, 126, 124],
            [240, 224, 190],
            [170, 84, 62],
            [40, 66, 38],
            [30, 60, 90],
        ] {
            assert_eq!(after(stays, Growth::SPRING), stays);
        }
    }

    #[test]
    fn straw_stays_straw_in_a_drought() {
        let dry = Growth {
            grass: 0.0,
            ..Growth::SPRING
        };
        assert_eq!(after([140, 116, 84], dry), [140, 116, 84]);
        let half = Growth {
            grass: 0.5,
            ..Growth::SPRING
        };
        let (some, all) = (
            after([140, 116, 84], half),
            after([140, 116, 84], Growth::SPRING),
        );
        assert!(140 > some[0] && some[0] > all[0], "{some:?} {all:?}");
    }
}
