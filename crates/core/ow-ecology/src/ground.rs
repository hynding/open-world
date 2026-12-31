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

/// Land in leaf that is darker than this in a picture is dark mostly for the shade between its
/// leaves. The plants there are drawn by themselves with shade of their own, so the ground
/// under them is as light as this makes it: half of what it was and the rest from here.
const SHADED_BELOW: f64 = 0.42;
/// How far such ground goes to the colour of old leaves and earth, and that colour against its
/// brightness.
const LITTER_SHARE: f64 = 0.4;
const LITTER: [f64; 3] = [1.1, 1.0, 0.68];
/// The least green against its red that earth among leaves has: less is a tiled roof.
const BROWN: f64 = 0.72;
/// Darker than this it is water or a shadow as it is.
const BLACK: [f64; 2] = [0.03, 0.08];

/// Pale ground that is greener or bluer than it is red is the stain of a pool or a painted roof
/// that a coarse picture spreads over what lies round it: how bright it is, the more of green
/// or blue against its red, and its blue against its green, which is less in lawns.
const PALE: [f64; 2] = [0.42, 0.55];
const COLD: [f64; 2] = [1.0, 1.05];
const NOT_LAWN: [f64; 2] = [0.76, 0.86];
/// The colour of bare ground against its brightness, which such stains are given.
const BARE: [f64; 3] = [1.07, 1.0, 0.86];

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

/// How much ground of a colour in a picture, red, green and blue from 0 to 255, looks like dry
/// grass or the earth it grows on, 0 to 1.
pub fn looks_dry(color: [f32; 3]) -> f64 {
    dry_share(color.map(|channel| f64::from(channel) / 255.0))
}

/// The brightness of a colour, 0 to 1.
fn brightness([red, green, blue]: [f64; 3]) -> f64 {
    0.3 * red + 0.6 * green + 0.1 * blue
}

/// Dark ground under plants as it is without their shade. Anything else stays as it is.
fn without_shade(color: [f64; 3]) -> [f64; 3] {
    let [red, green, blue] = color;
    let was = brightness(color);
    if was >= SHADED_BELOW || green <= blue || green < red * BROWN {
        return color;
    }
    let leafy = ramp((green - blue) / green.max(1e-3), [0.04, 0.16]) * ramp(was, BLACK);
    let bright = (was + SHADED_BELOW) * 0.5;
    let mut now = color;
    for (channel, litter) in now.iter_mut().zip(LITTER) {
        let lit = *channel * bright / was.max(1e-3);
        *channel = lerp(*channel, lerp(lit, bright * litter, LITTER_SHARE), leafy);
    }
    now
}

/// Pale ground without the stain of a pool beside it. Anything else stays as it is.
fn without_stain(color: [f64; 3]) -> [f64; 3] {
    let [red, green, blue] = color;
    let bright = brightness(color);
    let share = ramp(bright, PALE)
        * ramp(green.max(blue) / red.max(1e-3), COLD)
        * ramp(blue / green.max(1e-3), NOT_LAWN);
    let mut now = color;
    for (channel, bare) in now.iter_mut().zip(BARE) {
        *channel = lerp(*channel, bright * bare, share);
    }
    now
}

/// Colours a picture of the land taken in the dry season as the land looks
/// with this growth, takes the shade of plants off the ground between them and the stains of
/// pools off the ground round them. `pixels` holds four bytes each: red, green, blue and one
/// that is left alone. Streets, roofs and sand stay as they are.
pub fn color_ground(pixels: &mut [u8], growth: Growth) {
    let fresh = growth.grass.clamp(0.0, 1.0) * MOST_COVERED;
    for pixel in pixels.as_chunks_mut::<PIXEL_BYTES>().0 {
        let [red, green, blue, _] = pixel;
        let seen = [*red, *green, *blue].map(|channel| f64::from(channel) / 255.0);
        let covered = dry_share(seen) * fresh;
        let was = without_stain(without_shade(seen));
        if covered <= 0.0 && was == seen {
            continue;
        }
        let bright = brightness(was) * SHADE;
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
    fn straw_looks_dry_and_a_street_and_a_lawn_do_not() {
        assert!(looks_dry([128.0, 116.0, 78.0]) > 0.6);
        assert_eq!(looks_dry([120.0, 119.0, 117.0]), 0.0);
        assert_eq!(looks_dry([226.0, 208.0, 170.0]), 0.0);
    }

    #[test]
    fn dry_hills_turn_green_and_the_town_and_the_sand_do_not() {
        let hill = after([140, 116, 84], Growth::SPRING);
        assert!(hill[1] > hill[0] && hill[1] > hill[2], "{hill:?}");
        for stays in [
            [128, 126, 124],
            [240, 224, 190],
            [170, 84, 62],
            [30, 60, 90],
        ] {
            assert_eq!(after(stays, Growth::SPRING), stays);
        }
    }

    #[test]
    fn pale_ground_beside_a_pool_is_not_blue() {
        for stained in [[165, 198, 188], [170, 205, 210], [150, 180, 160]] {
            let [red, green, blue] = after(stained, Growth::SPRING);
            assert!(red > green && green > blue, "{stained:?}");
        }
        // A sunny lawn, snow and water keep their colours.
        let dry = Growth {
            grass: 0.0,
            ..Growth::SPRING
        };
        for stays in [[130, 170, 90], [250, 250, 250], [60, 110, 140]] {
            assert_eq!(after(stays, dry), stays);
        }
    }

    #[test]
    fn dark_brush_has_lighter_ground_between_its_plants() {
        for growth in [
            Growth::SPRING,
            Growth {
                grass: 0.0,
                ..Growth::SPRING
            },
        ] {
            let brush = after([40, 66, 38], growth);
            assert!(brush[1] > 80 && brush[1] < 110, "{brush:?}");
            assert!(brush[1] > brush[0] && brush[0] > brush[2], "{brush:?}");
        }
        // What is lighter before is no darker afterwards.
        let steps = [30_u8, 50, 70, 90, 110, 130].map(|green| {
            let shade = [green / 2 + green / 4, green, green / 2];
            after(shade, Growth::SPRING)[1]
        });
        assert!(steps.windows(2).all(|two| two[0] <= two[1]), "{steps:?}");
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
