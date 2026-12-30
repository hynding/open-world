//! Pictures in blocks, as graphics cards read them: an eighth of the memory of plain pixels.
//!
//! Four by four pixels take 8 bytes: a few colours, and which of them each pixel is nearest to.
//! That suits pictures of the ground, whose neighbouring pixels are much alike.

use ow_port_render::{BlockFormat, TextureData, TextureFormat};

/// A pixel's red, green and blue.
type Rgb = [i32; 3];
/// The pixels of a block, row by row from the top.
type Block = [Rgb; 16];

/// How much farther from the middle of its half than the first two of these steps the
/// brightest and darkest pixels of a half of an ETC2 block can be, by the number of the table.
const TABLES: [[i32; 2]; 8] = [
    [2, 8],
    [5, 17],
    [9, 29],
    [13, 42],
    [18, 60],
    [24, 80],
    [33, 106],
    [47, 183],
];

/// The same picture in blocks, with its smaller copies. One that cannot be written so, for its
/// size or its layout, comes back as it was.
pub(crate) fn in_blocks(picture: TextureData, format: BlockFormat) -> TextureData {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let fits = width.is_multiple_of(4) && height.is_multiple_of(4) && width * height > 0;
    if picture.format != TextureFormat::Rgba8Srgb
        || !fits
        || picture.pixels.len() != width * height * 4
    {
        return picture;
    }
    let encode = match format {
        BlockFormat::Bc1 => bc1,
        BlockFormat::Etc2 => etc2,
    };
    let bytes = BlockFormat::chain_bytes(picture.width, picture.height);
    let mut blocks = Vec::with_capacity(bytes as usize);
    let (mut width, mut height) = (width, height);
    let mut pixels: Vec<Rgb> = (picture.pixels.as_chunks::<4>().0.iter())
        .map(|[red, green, blue, _]| [*red, *green, *blue].map(i32::from))
        .collect();
    loop {
        for y in (0..height).step_by(4) {
            for x in (0..width).step_by(4) {
                let block: Block = std::array::from_fn(|at| {
                    let (x, y) = ((x + at % 4).min(width - 1), (y + at / 4).min(height - 1));
                    pixels.get(y * width + x).copied().unwrap_or_default()
                });
                blocks.extend_from_slice(&encode(&block));
            }
        }
        if width == 1 && height == 1 {
            break;
        }
        pixels = halved(&pixels, width, height);
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
    }
    TextureData {
        format: TextureFormat::Blocks(format),
        pixels: blocks,
        ..picture
    }
}

/// The picture half as large, each pixel the mean of the four it covers.
fn halved(pixels: &[Rgb], width: usize, height: usize) -> Vec<Rgb> {
    let at = |x: usize, y: usize| {
        let place = y.min(height - 1) * width + x.min(width - 1);
        pixels.get(place).copied().unwrap_or_default()
    };
    let (half_width, half_height) = ((width / 2).max(1), (height / 2).max(1));
    (0..half_width * half_height)
        .map(|place| {
            let (x, y) = (place % half_width * 2, place / half_width * 2);
            let four = [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)];
            sum(four.iter()).map(|sum| (sum + 2) / 4)
        })
        .collect()
}

fn sum<'a>(pixels: impl Iterator<Item = &'a Rgb>) -> Rgb {
    pixels.fold([0; 3], |sum, pixel| {
        std::array::from_fn(|channel| {
            sum.get(channel).copied().unwrap_or(0) + pixel.get(channel).copied().unwrap_or(0)
        })
    })
}

/// How far apart two colours are, squared.
fn apart([a, b, c]: Rgb, [d, e, f]: Rgb) -> i32 {
    (a - d) * (a - d) + (b - e) * (b - e) + (c - f) * (c - f)
}

/// Each channel of three colours made one by `mix`.
fn mixed(a: Rgb, b: Rgb, mix: impl Fn(i32, i32) -> i32) -> Rgb {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [mix(a0, b0), mix(a1, b1), mix(a2, b2)]
}

/// The number of steps of each channel in the 16 bits of an end of a BC1 block.
const ENDS: Rgb = [31, 63, 31];

/// The colour of an end of a BC1 block, from its steps.
fn end_color([red, green, blue]: Rgb) -> Rgb {
    [
        red << 3 | red >> 2,
        green << 2 | green >> 4,
        blue << 3 | blue >> 2,
    ]
}

/// The colours a BC1 block with such ends has, by the number each is chosen with.
fn four_colors(ends: [Rgb; 2]) -> [Rgb; 4] {
    let [a, b] = ends.map(end_color);
    let nearer = |a: Rgb, b: Rgb| mixed(a, b, |a, b| (2 * a + b) / 3);
    [a, b, nearer(a, b), nearer(b, a)]
}

/// Which of the colours is nearest to each pixel, two bits each, and how far off all are.
fn nearest(block: &Block, colors: &[Rgb; 4]) -> (u32, i32) {
    let (mut chosen, mut off) = (0, 0);
    for (at, pixel) in block.iter().enumerate() {
        let [a, b, c, d] = colors.map(|color| apart(*pixel, color));
        let (mut best, mut least) = (0, a);
        for (number, away) in [(1, b), (2, c), (3, d)] {
            if away < least {
                (best, least) = (number, away);
            }
        }
        chosen |= best << (2 * at);
        off += least;
    }
    (chosen, off)
}

/// A block as BC1.
fn bc1(block: &Block) -> [u8; 8] {
    let ends = ends_along(block);
    let mut best = (nearest(block, &four_colors(ends)), ends);
    // A step either way of one end or both often comes nearer, since the steps are coarse.
    for channel in 0..3 {
        for (first, second) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)] {
            if best.0.1 == 0 {
                break;
            }
            let mut ends = best.1;
            for (end, step) in ends.iter_mut().zip([first, second]) {
                if let (Some(value), Some(most)) = (end.get_mut(channel), ENDS.get(channel)) {
                    *value = (*value + step).clamp(0, *most);
                }
            }
            let tried = nearest(block, &four_colors(ends));
            if tried.1 < best.0.1 {
                best = (tried, ends);
            }
        }
    }
    let ((mut chosen, _), ends) = best;
    let [mut a, mut b] = ends.map(|[red, green, blue]| (red << 11 | green << 5 | blue) as u16);
    // The larger end comes first, or the block would have black in place of the fourth colour.
    if a < b {
        (a, b) = (b, a);
        chosen ^= 0x5555_5555;
    } else if a == b {
        chosen = 0;
    }
    let ([a0, a1], [b0, b1]) = (a.to_le_bytes(), b.to_le_bytes());
    let [c0, c1, c2, c3] = chosen.to_le_bytes();
    [a0, a1, b0, b1, c0, c1, c2, c3]
}

/// The ends, in steps, of the line through the colours of a block.
fn ends_along(block: &Block) -> [Rgb; 2] {
    let middle = sum(block.iter()).map(|sum| sum as f32 / 16.0);
    let from_middle = block.map(|[red, green, blue]| {
        let [r, g, b] = middle;
        [red as f32 - r, green as f32 - g, blue as f32 - b]
    });
    let dot = |[a, b, c]: [f32; 3], [d, e, f]: [f32; 3]| a * d + b * e + c * f;
    // The way they spread most, found by going the way the pixels pull a few times.
    let mut way = [1.0_f32; 3];
    for _ in 0..4 {
        let mut pulled = [0.0_f32; 3];
        for pixel in from_middle {
            let share = dot(pixel, way);
            for (sum, value) in pulled.iter_mut().zip(pixel) {
                *sum += share * value;
            }
        }
        let long = dot(pulled, pulled).sqrt();
        if long < 1e-3 {
            break;
        }
        way = pulled.map(|value| value / long);
    }
    let long2 = dot(way, way);
    let (mut least, mut most) = (0.0_f32, 0.0_f32);
    for pixel in from_middle {
        let along = dot(pixel, way) / long2;
        (least, most) = (least.min(along), most.max(along));
    }
    [most, least].map(|along| {
        std::array::from_fn(|channel| {
            let value = |of: &[f32; 3]| of.get(channel).copied().unwrap_or(0.0);
            let steps = ENDS.get(channel).copied().unwrap_or(0) as f32;
            let color = value(&middle) + value(&way) * along;
            (color / 255.0 * steps).round().clamp(0.0, steps) as i32
        })
    })
}

/// The place of a pixel of a block, row by row, in the order ETC2 has: column by column.
fn by_columns(at: usize) -> usize {
    at % 4 * 4 + at / 4
}

/// How far a pixel is brighter than the middle of its half, by its two bits.
fn brighter([little, much]: [i32; 2]) -> [i32; 4] {
    [little, much, -little, -much]
}

/// One half of an ETC2 block with its middle at `middle`: the number of its table, the bits of
/// its pixels and how far off it is.
fn half_of(block: &Block, is_in: impl Fn(usize) -> bool, middle: Rgb) -> (u64, u64, i32) {
    let mut best = (0, 0, i32::MAX);
    for (number, table) in TABLES.iter().enumerate() {
        let colors = brighter(*table).map(|by| middle.map(|channel| (channel + by).clamp(0, 255)));
        let (mut bits, mut off) = (0_u64, 0);
        for (at, pixel) in block.iter().enumerate().filter(|(at, _)| is_in(*at)) {
            let [a, b, c, d] = colors.map(|color| apart(*pixel, color));
            let (mut chosen, mut least) = (0_u64, a);
            for (number, away) in [(1, b), (2, c), (3, d)] {
                if away < least {
                    (chosen, least) = (number, away);
                }
            }
            let place = by_columns(at);
            bits |= (chosen & 1) << place | (chosen >> 1) << (place + 16);
            off += least;
        }
        if off < best.2 {
            best = (number as u64, bits, off);
        }
    }
    best
}

/// A block as ETC2: the best of two halves side by side, two halves one over the other, and
/// one even slope of colour.
fn etc2(block: &Block) -> [u8; 8] {
    let (mut best, mut off) = slope(block);
    for flip in [false, true] {
        let is_first = move |at: usize| if flip { at < 8 } else { at % 4 < 2 };
        let middle = |first: bool| {
            let half = block.iter().enumerate();
            let half = half.filter(|(at, _)| is_first(*at) == first);
            sum(half.map(|(_, pixel)| pixel)).map(|sum| (sum * 31 + 4 * 255) / (8 * 255))
        };
        let first = middle(true);
        // The second is written as what it is more than the first, from -4 to 3.
        let more = mixed(middle(false), first, |second, first| {
            (second - first).clamp(-4, 3)
        });
        let second = mixed(first, more, |first, more| first + more);
        let wide = |steps: Rgb| steps.map(|step| step << 3 | step >> 2);
        let (table_a, bits_a, off_a) = half_of(block, is_first, wide(first));
        let (table_b, bits_b, off_b) = half_of(block, |at| !is_first(at), wide(second));
        if off_a + off_b < off {
            off = off_a + off_b;
            let mut head = 0_u64;
            for (first, more) in first.into_iter().zip(more) {
                head = head << 8 | (first << 3 | more & 7) as u64;
            }
            let head = head << 8 | table_a << 5 | table_b << 2 | 2 | u64::from(flip);
            best = head << 32 | bits_a | bits_b;
        }
    }
    best.to_be_bytes()
}

/// A block as one even slope of colour, by its colour at the top left and those four pixels
/// to the right of it and below it, and how far off it is.
fn slope(block: &Block) -> (u64, i32) {
    const STEPS: Rgb = [63, 127, 63];
    // The plane nearest to all the pixels: its height in the middle and how it rises.
    let mean = |weight: &dyn Fn(usize) -> f32| -> [f32; 3] {
        let mut mean = [0.0_f32; 3];
        for (at, pixel) in block.iter().enumerate() {
            for (sum, value) in mean.iter_mut().zip(pixel) {
                *sum += weight(at) * *value as f32;
            }
        }
        mean
    };
    let middle = mean(&|_| 1.0 / 16.0);
    let right = mean(&|at| ((at % 4) as f32 - 1.5) / 20.0);
    let down = mean(&|at| ((at / 4) as f32 - 1.5) / 20.0);
    let corner = |x: f32, y: f32| -> Rgb {
        std::array::from_fn(|channel| {
            let value = |of: &[f32; 3]| of.get(channel).copied().unwrap_or(0.0);
            let color = value(&middle) + value(&right) * (x - 1.5) + value(&down) * (y - 1.5);
            let steps = STEPS.get(channel).copied().unwrap_or(0) as f32;
            (color / 255.0 * steps).round().clamp(0.0, steps) as i32
        })
    };
    let [o, h, v] = [corner(0.0, 0.0), corner(4.0, 0.0), corner(0.0, 4.0)];
    let wide = |[red, green, blue]: Rgb| {
        [
            red << 2 | red >> 4,
            green << 1 | green >> 6,
            blue << 2 | blue >> 4,
        ]
    };
    let (at_o, at_h, at_v) = (wide(o), wide(h), wide(v));
    let off = (block.iter().enumerate())
        .map(|(at, pixel)| {
            let (x, y) = ((at % 4) as i32, (at / 4) as i32);
            let across = mixed(at_h, at_o, |h, o| x * (h - o));
            let along = mixed(at_v, at_o, |v, o| y * (v - o) + 4 * o + 2);
            let color = mixed(across, along, |a, b| ((a + b) >> 2).clamp(0, 255));
            apart(*pixel, color)
        })
        .sum();
    let ([ro, go, bo], [rh, gh, bh], [rv, gv, bv]) = (
        o.map(|x| x as u64),
        h.map(|x| x as u64),
        v.map(|x| x as u64),
    );
    let mut bits = ro << 57
        | (go >> 6) << 56
        | (go & 63) << 49
        | (bo >> 5) << 48
        | (bo >> 3 & 3) << 43
        | (bo & 7) << 39
        | (rh >> 1) << 34
        | 1 << 33
        | (rh & 1) << 32
        | gh << 25
        | bh << 19
        | rv << 13
        | gv << 6
        | bv;
    // A decoder knows such a block by its blue, which goes past its range where the block is
    // read as two halves, while the red and the green do not. Bits with no meaning see to it.
    let read = |low: u32| ((bits >> (low + 3) & 31) as i32, (bits >> low & 7) as i32);
    let goes_past = |(first, more): (i32, i32)| {
        let second = first + if more > 3 { more - 8 } else { more };
        !(0..=31).contains(&second)
    };
    let (red, green) = (goes_past(read(56)), goes_past(read(48)));
    bits |= u64::from(red) << 63 | u64::from(green) << 55;
    let (first, more) = (bits >> 43 & 3, bits >> 40 & 3);
    bits |= if first + more >= 4 { 7 << 45 } else { 1 << 42 };
    (bits, off)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pixels of a BC1 block, as a graphics card has them.
    fn read_bc1(block: &[u8]) -> Block {
        let [a, b] = [0, 2].map(|at| i32::from(u16::from_le_bytes([block[at], block[at + 1]])));
        let steps = |end: i32| [end >> 11, end >> 5 & 63, end & 31];
        let mut colors = four_colors([a, b].map(steps));
        if a <= b {
            colors[3] = [0; 3];
        }
        let chosen = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
        std::array::from_fn(|at| colors[(chosen >> (2 * at) & 3) as usize])
    }

    /// The pixels of an ETC2 block, as the format's description has them.
    fn read_etc2(block: &[u8]) -> Block {
        let bits = u64::from_be_bytes(block.try_into().unwrap());
        let of = |high: u32, low: u32| (bits >> low & ((1 << (high - low + 1)) - 1)) as i32;
        let signed = |value: i32| if value > 3 { value - 8 } else { value };
        assert_eq!(of(33, 33), 1);
        let first = [of(63, 59), of(55, 51), of(47, 43)];
        let more = [of(58, 56), of(50, 48), of(42, 40)].map(signed);
        let second = mixed(first, more, |a, b| a + b);
        if !(0..=31).contains(&second[2]) {
            assert!((0..=31).contains(&second[0]) && (0..=31).contains(&second[1]));
            let six = |value: i32| value << 2 | value >> 4;
            let seven = |value: i32| value << 1 | value >> 6;
            let blue = of(48, 48) << 5 | of(44, 43) << 3 | of(41, 39);
            let green = of(56, 56) << 6 | of(54, 49);
            let o = [six(of(62, 57)), seven(green), six(blue)];
            let red = of(38, 34) << 1 | of(32, 32);
            let h = [six(red), seven(of(31, 25)), six(of(24, 19))];
            let v = [six(of(18, 13)), seven(of(12, 6)), six(of(5, 0))];
            return std::array::from_fn(|at| {
                let (x, y) = ((at % 4) as i32, (at / 4) as i32);
                std::array::from_fn(|c| {
                    ((x * (h[c] - o[c]) + y * (v[c] - o[c]) + 4 * o[c] + 2) >> 2).clamp(0, 255)
                })
            });
        }
        std::array::from_fn(|at| {
            let is_first = if of(32, 32) == 1 { at < 8 } else { at % 4 < 2 };
            let (middle, table) = if is_first {
                (first, of(39, 37))
            } else {
                (second, of(36, 34))
            };
            let place = by_columns(at) as u32;
            let chosen = of(place, place) | of(place + 16, place + 16) << 1;
            let by = brighter(TABLES[table as usize])[chosen as usize];
            middle.map(|step| ((step << 3 | step >> 2) + by).clamp(0, 255))
        })
    }

    /// Ground as pictures of it are: slow changes, a road, and some noise.
    fn ground(side: u32) -> TextureData {
        let mut pixels = Vec::new();
        for y in 0..side {
            for x in 0..side {
                let slow = (f64::from(x) * 0.07).sin() + (f64::from(y) * 0.045).cos();
                let noise = f64::from((x * 73 + y * 151) % 11);
                let road = if (x + y / 3) % 40 < 5 { 45.0 } else { 0.0 };
                for (base, swing) in [(92.0, 22.0), (88.0, 16.0), (66.0, 12.0)] {
                    pixels.push((base + swing * slow + noise + road) as u8);
                }
                pixels.push(255);
            }
        }
        TextureData {
            width: side,
            height: side,
            format: TextureFormat::Rgba8Srgb,
            pixels,
            repeat: false,
        }
    }

    /// How far off a picture read back is at its full size, as the root of the mean square.
    fn off_by(before: &TextureData, after: &TextureData, read: fn(&[u8]) -> Block) -> f64 {
        let (side, blocks) = (before.width as usize, before.width as usize / 4);
        let mut sum = 0.0;
        for (at, pixel) in before.pixels.chunks(4).enumerate() {
            let (x, y) = (at % side, at / side);
            let start = (y / 4 * blocks + x / 4) * 8;
            let read = read(&after.pixels[start..start + 8]);
            let rgb = [pixel[0], pixel[1], pixel[2]].map(i32::from);
            sum += f64::from(apart(rgb, read[y % 4 * 4 + x % 4]));
        }
        (sum / (side * side * 3) as f64).sqrt()
    }

    #[test]
    fn ground_in_blocks_looks_as_it_did() {
        let before = ground(64);
        for (format, read) in [
            (BlockFormat::Bc1, read_bc1 as fn(&[u8]) -> Block),
            (BlockFormat::Etc2, read_etc2),
        ] {
            let after = in_blocks(before.clone(), format);
            assert_eq!(after.validate(), Ok(()));
            assert_eq!(after.format, TextureFormat::Blocks(format));
            // With the smaller copies, against the pixels of the whole one alone.
            assert!(after.pixels.len() * 5 < before.pixels.len());
            let off = off_by(&before, &after, read);
            assert!(off < 3.5, "{format:?} is {off:.2} of 255 off");
        }
    }

    #[test]
    fn an_even_slope_of_colour_is_kept_in_etc2() {
        let block: Block = std::array::from_fn(|at| {
            let (x, y) = ((at % 4) as i32, (at / 4) as i32);
            [60 + 9 * x, 130 - 7 * y, 40 + 4 * x + 5 * y]
        });
        let read = read_etc2(&etc2(&block));
        for (before, after) in block.iter().zip(read) {
            assert!(apart(*before, after) <= 12, "{before:?} {after:?}");
        }
    }

    #[test]
    fn plain_colours_come_back() {
        for color in [[0; 3], [255; 3], [148, 130, 104], [7, 200, 31]] {
            let block = [color; 16];
            for read in [read_bc1(&bc1(&block)), read_etc2(&etc2(&block))] {
                for pixel in read {
                    assert!(apart(color, pixel) <= 16, "{color:?} {pixel:?}");
                }
            }
        }
    }

    #[test]
    fn a_picture_that_does_not_fit_blocks_stays_as_it_is() {
        let odd = TextureData {
            width: 2,
            height: 2,
            pixels: vec![9; 16],
            ..ground(4)
        };
        assert_eq!(in_blocks(odd.clone(), BlockFormat::Bc1), odd);
    }
}
