//! A film as a file: pictures one after another in an AVI file, each of them a JPEG file.
//!
//! It is large for what it shows, and every player of films knows it. Nothing has to be
//! worked out over several pictures, so it can be written wherever the game runs.

/// The longest a film's file gets, in bytes. Browsers put it together in memory.
pub(crate) const MOST_BYTES: usize = 240 * 1024 * 1024;
/// The bytes of the lists before the first picture, from the beginning of the file.
const BEFORE_PICTURES: usize = 224;
/// An index says that each picture stands by itself.
const KEYFRAME: u32 = 0x10;
/// The file has an index.
const HAS_INDEX: u32 = 0x10;

/// A film being written.
#[derive(Debug, Clone)]
pub(crate) struct Avi {
    size_px: (u32, u32),
    per_second: u32,
    /// The pictures, each with its name and its length before it.
    body: Vec<u8>,
    /// Where each begins, from the word before the first, and how long it is.
    index: Vec<(u32, u32)>,
}

fn word(to: &mut Vec<u8>, value: u32) {
    to.extend_from_slice(&value.to_le_bytes());
}

fn half(to: &mut Vec<u8>, value: u16) {
    to.extend_from_slice(&value.to_le_bytes());
}

fn small(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

impl Avi {
    /// A film whose pictures are of one size, in pixels, and so many a second.
    pub(crate) fn new(size_px: (u32, u32), per_second: u32) -> Self {
        Self {
            size_px,
            per_second: per_second.max(1),
            body: Vec::new(),
            index: Vec::new(),
        }
    }

    /// How large its pictures are, in pixels.
    pub(crate) fn size_px(&self) -> (u32, u32) {
        self.size_px
    }

    /// Adds a picture, the bytes of a JPEG file. Returns false when the film is as long as a
    /// file gets.
    pub(crate) fn add(&mut self, jpeg: &[u8]) -> bool {
        if self.body.len() + jpeg.len() + 9 > MOST_BYTES {
            return false;
        }
        // The word "movi" stands before the first.
        let at = small(self.body.len() + 4);
        self.body.extend_from_slice(b"00dc");
        word(&mut self.body, small(jpeg.len()));
        self.body.extend_from_slice(jpeg);
        if jpeg.len() % 2 == 1 {
            self.body.push(0);
        }
        self.index.push((at, small(jpeg.len())));
        true
    }

    /// How many pictures there are.
    pub(crate) fn pictures(&self) -> usize {
        self.index.len()
    }

    /// The whole file.
    pub(crate) fn finish(self) -> Vec<u8> {
        let (wide_px, high_px) = self.size_px;
        let count = small(self.index.len());
        let largest = self.index.iter().map(|(_, long)| *long).max().unwrap_or(0);
        let index_bytes = self.index.len() * 16;
        let mut out = Vec::with_capacity(BEFORE_PICTURES + self.body.len() + 8 + index_bytes);
        out.extend_from_slice(b"RIFF");
        word(
            &mut out,
            small(BEFORE_PICTURES - 8 + self.body.len() + 8 + index_bytes),
        );
        out.extend_from_slice(b"AVI LIST");
        word(&mut out, 192);
        out.extend_from_slice(b"hdrlavih");
        word(&mut out, 56);
        for value in [
            1_000_000 / self.per_second,
            largest.saturating_mul(self.per_second),
            0,
            HAS_INDEX,
            count,
            0,
            1,
            largest,
            wide_px,
            high_px,
            0,
            0,
            0,
            0,
        ] {
            word(&mut out, value);
        }
        out.extend_from_slice(b"LIST");
        word(&mut out, 116);
        out.extend_from_slice(b"strlstrh");
        word(&mut out, 56);
        out.extend_from_slice(b"vidsMJPG");
        for value in [0, 0, 0, 1, self.per_second, 0, count, largest, u32::MAX, 0] {
            word(&mut out, value);
        }
        for value in [0, 0, wide_px, high_px] {
            half(&mut out, u16::try_from(value).unwrap_or(u16::MAX));
        }
        out.extend_from_slice(b"strf");
        word(&mut out, 40);
        for value in [40, wide_px, high_px] {
            word(&mut out, value);
        }
        half(&mut out, 1);
        half(&mut out, 24);
        out.extend_from_slice(b"MJPG");
        word(&mut out, wide_px.saturating_mul(high_px).saturating_mul(3));
        for _ in 0..4 {
            word(&mut out, 0);
        }
        out.extend_from_slice(b"LIST");
        word(&mut out, small(self.body.len() + 4));
        out.extend_from_slice(b"movi");
        out.extend_from_slice(&self.body);
        out.extend_from_slice(b"idx1");
        word(&mut out, small(index_bytes));
        for (at, long) in self.index {
            out.extend_from_slice(b"00dc");
            for value in [KEYFRAME, at, long] {
                word(&mut out, value);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word_at(file: &[u8], at: usize) -> usize {
        u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize
    }

    #[test]
    fn the_lists_of_a_file_are_as_long_as_they_say_and_the_index_leads_to_the_pictures() {
        let mut film = Avi::new((640, 360), 24);
        let pictures: [&[u8]; 3] = [&[1, 2, 3], &[4, 5, 6, 7], &[8]];
        for picture in pictures {
            assert!(film.add(picture));
        }
        assert_eq!(film.pictures(), 3);
        let file = film.finish();
        assert_eq!(word_at(&file, 4) + 8, file.len());
        // The list of headers ends where the list of pictures begins.
        assert_eq!(&file[12..16], b"LIST");
        let movie = 12 + 8 + word_at(&file, 16);
        assert_eq!(movie + 12, BEFORE_PICTURES);
        assert_eq!(&file[movie..movie + 4], b"LIST");
        assert_eq!(&file[movie + 8..movie + 12], b"movi");
        let index = movie + 8 + word_at(&file, movie + 4);
        assert_eq!(&file[index..index + 4], b"idx1");
        assert_eq!(index + 8 + word_at(&file, index + 4), file.len());
        for (nth, picture) in pictures.iter().enumerate() {
            let entry = index + 8 + nth * 16;
            let at = movie + 8 + word_at(&file, entry + 8);
            assert_eq!(&file[at..at + 4], b"00dc");
            assert_eq!(word_at(&file, at + 4), picture.len());
            assert_eq!(&&file[at + 8..at + 8 + picture.len()], picture);
        }
    }
}
