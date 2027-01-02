//! Checks of the pictures a codec adapter decodes.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_port_codec::{CodecPort, PictureAsk};
use ow_port_render::{TextureData, TextureFormat};

/// A JPEG of 32 by 16 pixels: red on the left half and blue on the right.
const HALVES: &[u8] = include_bytes!("samples/halves.jpg");
const HALVES_SIZE: (u32, u32) = (32, 16);
const HALVES_COLORS: [[u8; 3]; 2] = [[200, 60, 40], [40, 90, 200]];
/// A JPEG of 16 by 8 grey pixels.
const GREY: &[u8] = include_bytes!("samples/grey.jpg");
const GREY_COLOR: u8 = 150;
/// How far a colour of a JPEG may be from what it was made of.
const JPEG_NEAR: u8 = 6;
/// The largest side the checks ask for, in pixels.
const MOST_PX: u32 = 64;

/// The kinds of pixels a PNG can have, by their number in the file.
#[derive(Clone, Copy)]
enum Png {
    Grey = 0,
    Rgb = 2,
    Palette = 3,
    GreyAlpha = 4,
    Rgba = 6,
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ if crc & 1 == 1 { 0xEDB8_8320 } else { 0 }
        })
    })
}

fn adler32(bytes: &[u8]) -> u32 {
    let (a, b) = bytes.iter().fold((1_u32, 0_u32), |(a, b), byte| {
        let a = (a + u32::from(*byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    (b << 16) | a
}

/// A PNG of a few pixels, `width` to a row, which is not packed. `rows` are the bytes of its
/// pixels, and `more` the chunks that come before them.
fn png(
    kind: Png,
    bits: u8,
    (width, height): (u32, u32),
    rows: &[&[u8]],
    more: &[(&[u8; 4], &[u8])],
) -> Vec<u8> {
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[u8]| {
        file.extend((data.len() as u32).to_be_bytes());
        let named = [&name[..], data].concat();
        file.extend(&named);
        file.extend(crc32(&named).to_be_bytes());
    };
    let mut head = [width.to_be_bytes(), height.to_be_bytes()].concat();
    head.extend([bits, kind as u8, 0, 0, 0]);
    chunk(b"IHDR", &head);
    for (name, data) in more {
        chunk(name, data);
    }
    // Each row begins with how it was filtered: not at all.
    let plain: Vec<u8> = rows.iter().flat_map(|row| [&[0], *row].concat()).collect();
    let long = plain.len() as u16;
    let mut packed = vec![0x78, 0x01, 1];
    packed.extend(long.to_le_bytes());
    packed.extend((!long).to_le_bytes());
    packed.extend(&plain);
    packed.extend(adler32(&plain).to_be_bytes());
    chunk(b"IDAT", &packed);
    chunk(b"IEND", &[]);
    file
}

fn rgba_png() -> Vec<u8> {
    let rows: [&[u8]; 2] = [
        &[255, 0, 0, 255, 0, 255, 0, 128],
        &[0, 0, 255, 0, 9, 8, 7, 1],
    ];
    png(Png::Rgba, 8, (2, 2), &rows, &[])
}

fn decode(port: &dyn CodecPort, bytes: &[u8]) -> Result<TextureData, String> {
    let picture = must(port.decode_image(bytes, MOST_PX), "decode_image")?;
    ensure_eq(
        picture.format,
        TextureFormat::Rgba8Srgb,
        "how it is laid out",
    )?;
    must(picture.validate(), "validate")?;
    Ok(picture)
}

fn ensure_near(pixel: &[u8], color: [u8; 3]) -> Result<(), String> {
    let is_near = pixel
        .iter()
        .zip(color)
        .all(|(is, was)| is.abs_diff(was) <= JPEG_NEAR);
    ensure(is_near && pixel.get(3) == Some(&255), || {
        format!("{pixel:?} where {color:?} was meant")
    })
}

/// Runs the checks for an adapter that decodes pictures: PNG and JPEG, which every one has to
/// know. What else it reads is its own affair.
pub fn check_pictures(port: &dyn CodecPort) -> Report {
    let mut report = Report::new("pictures");

    report.check(
        "a PNG comes out as it was made, with what shows through",
        || {
            let picture = decode(port, &rgba_png())?;
            ensure_eq((picture.width, picture.height), (2, 2), "its size")?;
            let pixels = [255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 9, 8, 7, 1];
            ensure_eq(picture.pixels.as_slice(), &pixels, "its pixels")
        },
    );

    report.check(
        "every kind of PNG becomes red, green, blue and alpha",
        || {
            let size = (2, 1);
            let palette: [(&[u8; 4], &[u8]); 2] =
                [(b"PLTE", &[1, 2, 3, 40, 50, 60]), (b"tRNS", &[255, 77])];
            let kinds = [
                (
                    "grey",
                    png(Png::Grey, 8, size, &[&[0, 200]], &[]),
                    [0, 0, 0, 255, 200, 200, 200, 255],
                ),
                (
                    "grey of one bit",
                    png(Png::Grey, 1, size, &[&[0b0100_0000]], &[]),
                    [0, 0, 0, 255, 255, 255, 255, 255],
                ),
                (
                    "colours",
                    png(Png::Rgb, 8, size, &[&[1, 2, 3, 4, 5, 6]], &[]),
                    [1, 2, 3, 255, 4, 5, 6, 255],
                ),
                (
                    "colours of sixteen bits",
                    png(
                        Png::Rgb,
                        16,
                        size,
                        &[&[255, 255, 0, 0, 128, 128, 7, 7, 8, 8, 9, 9]],
                        &[],
                    ),
                    [255, 0, 128, 255, 7, 8, 9, 255],
                ),
                (
                    "a palette",
                    png(Png::Palette, 8, size, &[&[1, 0]], &palette),
                    [40, 50, 60, 77, 1, 2, 3, 255],
                ),
                (
                    "grey and alpha",
                    png(Png::GreyAlpha, 8, size, &[&[9, 255, 90, 3]], &[]),
                    [9, 9, 9, 255, 90, 90, 90, 3],
                ),
            ];
            for (kind, file, pixels) in kinds {
                let picture = decode(port, &file).map_err(|why| format!("{kind}: {why}"))?;
                ensure_eq(picture.pixels.as_slice(), &pixels, kind)?;
            }
            Ok(())
        },
    );

    report.check("a JPEG comes out in its colours, or in its greys", || {
        let picture = decode(port, HALVES)?;
        ensure_eq((picture.width, picture.height), HALVES_SIZE, "its size")?;
        let (pixels, _) = picture.pixels.as_chunks::<4>();
        // Well inside each half, in the first row.
        for (at, color) in [4, 27].into_iter().zip(HALVES_COLORS) {
            ensure_near(&pixels[at], color)?;
        }
        let picture = decode(port, GREY)?;
        ensure_near(&picture.pixels[..4], [GREY_COLOR; 3])
    });

    report.check("a picture larger than was asked for is refused", || {
        for (file, side) in [(rgba_png(), 2), (HALVES.to_vec(), 32)] {
            must(port.decode_image(&file, side), "one as large as may be")?;
            ensure_err(
                port.decode_image(&file, side - 1).map(|it| it.width),
                "one larger than may be",
            )?;
        }
        // It says that it is huge, and nothing may be made ready for that.
        let huge = png(Png::Rgba, 8, (u32::MAX / 2, u32::MAX / 2), &[&[0; 4]], &[]);
        ensure_err(
            port.decode_image(&huge, u32::MAX).map(|it| it.width),
            "one as large as a country",
        )
    });

    report.check(
        "how a picture is wanted changes nothing of a plain one",
        || {
            let ask = PictureAsk {
                max_size: MOST_PX,
                blocks: None,
            };
            let asked = must(port.decode_picture(&rgba_png(), ask), "decode_picture")?;
            ensure_eq(asked, decode(port, &rgba_png())?, "the picture")
        },
    );

    report.check("a spoiled file is an error or a sound picture", || {
        for file in [rgba_png(), HALVES.to_vec(), GREY.to_vec()] {
            let pieces = (0..file.len()).map(|long| file[..long].to_vec());
            let spoiled = (0..file.len()).map(|at| {
                let mut spoiled = file.clone();
                spoiled[at] ^= 0x55;
                spoiled
            });
            for bytes in pieces.chain(spoiled) {
                if let Ok(picture) = port.decode_image(&bytes, MOST_PX) {
                    must(picture.validate(), "what came of a spoiled file")?;
                }
            }
        }
        Ok(())
    });

    report
}
