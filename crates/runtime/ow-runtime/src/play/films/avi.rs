//! A film as a file: pictures one after another in an AVI file, each of them a JPEG file, and
//! beside each what is heard meanwhile, as plain numbers.
//!
//! It is large for what it shows, and every player of films knows it. Nothing has to be
//! worked out over several pictures, so it can be written wherever the game runs.

/// The longest a film's file gets, in bytes. Browsers put it together in memory.
pub(crate) const MOST_BYTES: usize = 240 * 1024 * 1024;
/// The bytes of the lists before the first picture, from the beginning of the file, and how
/// many more there are in a film with sound.
const BEFORE_PICTURES: usize = 224;
const FOR_SOUND: usize = 102;
/// The bytes of one moment of sound: two samples of 16 bits.
pub(crate) const MOMENT_BYTES: u32 = 4;
/// What pictures and sound are called in the file.
const PICTURE: [u8; 4] = *b"00dc";
const SOUND: [u8; 4] = *b"01wb";
/// An index says that each picture stands by itself.
const KEYFRAME: u32 = 0x10;
/// The file has an index.
const HAS_INDEX: u32 = 0x10;

/// A film being written.
#[derive(Debug, Clone)]
pub(crate) struct Avi {
    size_px: (u32, u32),
    per_second: u32,
    /// How many moments of sound there are to a second, if there is any.
    sound_hz: Option<u32>,
    /// The pictures and the sound, each with its name and its length before it.
    body: Vec<u8>,
    /// What each is, where it begins, from the word before the first, and how long it is.
    index: Vec<([u8; 4], u32, u32)>,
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
    /// A film whose pictures are of one size, in pixels, and so many a second, with sound of
    /// so many moments a second if it has any.
    pub(crate) fn new(size_px: (u32, u32), per_second: u32, sound_hz: Option<u32>) -> Self {
        Self {
            size_px,
            per_second: per_second.max(1),
            sound_hz: sound_hz.filter(|hz| *hz > 0),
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
        self.put(PICTURE, jpeg)
    }

    /// Adds what is heard with the picture that was just added: two whole numbers of 16 bits
    /// for each moment, the left one and then the right one. Returns the same. A film without
    /// sound takes none.
    pub(crate) fn add_sound(&mut self, moments: &[u8]) -> bool {
        self.sound_hz.is_none() || moments.is_empty() || self.put(SOUND, moments)
    }

    fn put(&mut self, what: [u8; 4], bytes: &[u8]) -> bool {
        if self.body.len() + bytes.len() + 9 > MOST_BYTES {
            return false;
        }
        // The word "movi" stands before the first.
        let at = small(self.body.len() + 4);
        self.body.extend_from_slice(&what);
        word(&mut self.body, small(bytes.len()));
        self.body.extend_from_slice(bytes);
        if bytes.len() % 2 == 1 {
            self.body.push(0);
        }
        self.index.push((what, at, small(bytes.len())));
        true
    }

    /// How long all of one kind is, in bytes, how many there are and how long the longest is.
    fn all(&self, what: [u8; 4]) -> (u32, u32, u32) {
        let lengths = self.index.iter().filter(|(is, ..)| *is == what);
        lengths.fold((0, 0, 0), |(bytes, count, most), (.., long)| {
            (bytes + long, count + 1, most.max(*long))
        })
    }

    /// How many pictures there are.
    pub(crate) fn pictures(&self) -> usize {
        self.all(PICTURE).1 as usize
    }

    /// How much sound there is, in seconds.
    pub(crate) fn sound_s(&self) -> f64 {
        let moments = f64::from(self.all(SOUND).0 / MOMENT_BYTES);
        self.sound_hz.map_or(0.0, |hz| moments / f64::from(hz))
    }

    /// The whole file.
    pub(crate) fn finish(self) -> Vec<u8> {
        let (wide_px, high_px) = self.size_px;
        let (_, count, largest) = self.all(PICTURE);
        let (sound_bytes, _, loudest) = self.all(SOUND);
        let sound = self.sound_hz.map(|hz| (hz, sound_bytes, loudest));
        let sound_a_second = self.sound_hz.unwrap_or(0).saturating_mul(MOMENT_BYTES);
        let for_sound = if sound.is_some() { FOR_SOUND } else { 0 };
        let before = BEFORE_PICTURES + for_sound;
        let index_bytes = self.index.len() * 16;
        let mut out = Vec::with_capacity(before + self.body.len() + 8 + index_bytes);
        out.extend_from_slice(b"RIFF");
        word(&mut out, small(before + self.body.len() + index_bytes));
        out.extend_from_slice(b"AVI LIST");
        word(&mut out, small(192 + for_sound));
        out.extend_from_slice(b"hdrlavih");
        word(&mut out, 56);
        for value in [
            1_000_000 / self.per_second,
            (largest.saturating_mul(self.per_second)).saturating_add(sound_a_second),
            0,
            HAS_INDEX,
            count,
            0,
            1 + u32::from(sound.is_some()),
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
        if let Some(sound) = sound {
            sound_lists(&mut out, sound);
        }
        out.extend_from_slice(b"LIST");
        word(&mut out, small(self.body.len() + 4));
        out.extend_from_slice(b"movi");
        out.extend_from_slice(&self.body);
        out.extend_from_slice(b"idx1");
        word(&mut out, small(index_bytes));
        for (what, at, long) in self.index {
            out.extend_from_slice(&what);
            for value in [KEYFRAME, at, long] {
                word(&mut out, value);
            }
        }
        out
    }
}

/// The lists that say what sound there is: its moments a second, all its bytes, and the most of
/// them in one piece.
fn sound_lists(out: &mut Vec<u8>, (hz, bytes, most): (u32, u32, u32)) {
    let a_second = hz.saturating_mul(MOMENT_BYTES);
    out.extend_from_slice(b"LIST");
    word(out, small(FOR_SOUND - 8));
    out.extend_from_slice(b"strlstrh");
    word(out, 56);
    out.extend_from_slice(b"auds");
    let moments = bytes / MOMENT_BYTES;
    // It is counted in moments: so many bytes each, and so many moments a second.
    for value in [
        0,
        0,
        0,
        0,
        MOMENT_BYTES,
        a_second,
        0,
        moments,
        most,
        u32::MAX,
        MOMENT_BYTES,
    ] {
        word(out, value);
    }
    for _ in 0..4 {
        half(out, 0);
    }
    out.extend_from_slice(b"strf");
    word(out, 18);
    // Plain numbers, two at a time.
    half(out, 1);
    half(out, 2);
    word(out, hz);
    word(out, a_second);
    half(out, u16::try_from(MOMENT_BYTES).unwrap_or(4));
    half(out, 16);
    half(out, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word_at(file: &[u8], at: usize) -> usize {
        u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize
    }

    /// Walks the file by what it says of its own lengths. Returns the pieces its index leads
    /// to.
    fn pieces(file: &[u8], before: usize) -> Vec<(Vec<u8>, Vec<u8>)> {
        assert_eq!(word_at(file, 4) + 8, file.len());
        // The list of headers ends where the list of pictures begins.
        assert_eq!(&file[12..16], b"LIST");
        let movie = 12 + 8 + word_at(file, 16);
        assert_eq!(movie + 12, before);
        // Each list in it is as long as it says too.
        let mut at = 24;
        while at < movie {
            at += 8 + word_at(file, at + 4);
        }
        assert_eq!(at, movie);
        assert_eq!(&file[movie..movie + 4], b"LIST");
        assert_eq!(&file[movie + 8..movie + 12], b"movi");
        let index = movie + 8 + word_at(file, movie + 4);
        assert_eq!(&file[index..index + 4], b"idx1");
        assert_eq!(index + 8 + word_at(file, index + 4), file.len());
        (index + 8..file.len())
            .step_by(16)
            .map(|entry| {
                let at = movie + 8 + word_at(file, entry + 8);
                let long = word_at(file, at + 4);
                assert_eq!(long, word_at(file, entry + 12));
                assert_eq!(file[at..at + 4], file[entry..entry + 4]);
                (
                    file[at..at + 4].to_vec(),
                    file[at + 8..at + 8 + long].to_vec(),
                )
            })
            .collect()
    }

    #[test]
    fn the_lists_of_a_file_are_as_long_as_they_say_and_the_index_leads_to_the_pictures() {
        let mut film = Avi::new((640, 360), 24, None);
        let pictures: [&[u8]; 3] = [&[1, 2, 3], &[4, 5, 6, 7], &[8]];
        for picture in pictures {
            assert!(film.add(picture));
            // It says that it has no sound, and so it has none.
            assert!(film.add_sound(&[1, 0, 2, 0]));
        }
        assert_eq!((film.pictures(), film.sound_s()), (3, 0.0));
        let pieces = pieces(&film.finish(), BEFORE_PICTURES);
        assert_eq!(pieces.len(), 3);
        for ((what, held), picture) in pieces.iter().zip(pictures) {
            assert_eq!((&what[..], &held[..]), (&b"00dc"[..], picture));
        }
    }

    #[test]
    fn what_is_heard_stands_beside_each_picture() {
        let mut film = Avi::new((640, 360), 24, Some(48_000));
        for nth in 0..48_u8 {
            assert!(film.add(&[nth; 5]));
            assert!(film.add_sound(&[nth; 8_000]));
        }
        assert_eq!((film.pictures(), film.sound_s()), (48, 2.0));
        let file = film.finish();
        assert_eq!(word_at(&file, 32 + 24), 2, "streams");
        let pieces = pieces(&file, BEFORE_PICTURES + FOR_SOUND);
        assert_eq!(pieces.len(), 96);
        for (nth, pair) in pieces.chunks(2).enumerate() {
            assert_eq!(pair[0], (b"00dc".to_vec(), vec![nth as u8; 5]));
            assert_eq!(pair[1], (b"01wb".to_vec(), vec![nth as u8; 8_000]));
        }
    }
}
