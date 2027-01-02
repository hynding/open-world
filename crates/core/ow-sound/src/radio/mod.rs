//! Radio stations.
//!
//! Every station is made up: its name, its songs, which are written as they
//! are played, and what is said between them. Nothing here is a recording
//! or is taken from one.
//!
//! A station plays the same at the same moment to everyone. [`Radio`] can be
//! tuned in at any time and works out only what is about to be heard.

mod lines;
mod songs;
mod speech;
pub(crate) mod tones;

use songs::{SONG_S, Song};
use speech::Speaker;
use tones::{Note, Waves};

/// Samples a second of what a [`Radio`] plays. It carries up to 12 kHz, which
/// is less than broadcast radio does and as much as a car's doors let out.
pub const RADIO_HZ: u32 = 24_000;
/// What is said is over within this long, in seconds, and a song begins.
const SAYS_WITHIN_S: f32 = 10.0;
/// How long a song and what is said before it take, in samples.
const SLOT: u64 = (SAYS_WITHIN_S + SONG_S) as u64 * RADIO_HZ as u64;
/// How far ahead of each other the stations are, in seconds, so that they do
/// not all talk at once.
const APART_S: f64 = 37.0;
/// How loud a voice is beside the music.
const SPOKEN: f32 = 0.95;
/// No note is held longer than this many bars.
const HELD_BARS: u32 = 2;

/// A radio station.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Station {
    /// Guitars with a shaking amplifier.
    Undertow,
    /// Slow songs with an electric piano.
    Porchlight,
    /// Cumbias, spoken for in Spanish.
    DosMareas,
    /// Machines to dance to.
    Halogen,
    /// A jazz trio.
    LampRoom,
    /// One person with a guitar on a street corner. Nobody speaks before
    /// their songs, and no dial has it.
    Street,
    /// A band on a stage, which plays what Undertow does. It does not speak
    /// either, and is on no dial.
    Stage,
    /// The drums of a parade, which do not speak and are on no dial either.
    Drums,
}

/// What a station can speak of besides itself.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OnAir {
    /// The hour of the day, 0 to 24.
    pub hour: f64,
    /// Whether the roads are wet.
    pub is_wet: bool,
}

impl Station {
    /// Every station on the dial, in its order.
    pub const ALL: [Self; 5] = [
        Self::Undertow,
        Self::Porchlight,
        Self::DosMareas,
        Self::Halogen,
        Self::LampRoom,
    ];

    /// What it calls itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::Undertow => "Undertow",
            Self::Porchlight => "Porchlight",
            Self::DosMareas => "Dos Mareas",
            Self::Halogen => "Halogen",
            Self::LampRoom => "The Lamp Room",
            Self::Street => "Someone with a guitar",
            Self::Stage => "A band",
            Self::Drums => "Drums",
        }
    }

    /// What it plays, in a word or two.
    pub fn plays(self) -> &'static str {
        match self {
            Self::Undertow => "surf guitar",
            Self::Porchlight => "slow and mellow",
            Self::DosMareas => "cumbia",
            Self::Halogen => "dance",
            Self::LampRoom => "jazz",
            Self::Street => "guitar by itself",
            Self::Stage => "surf guitar on a stage",
            Self::Drums => "a march on drums",
        }
    }

    /// What its songs are played at, so that all stations are as loud.
    fn gain(self) -> f32 {
        match self {
            Self::Undertow | Self::Stage => 0.34,
            Self::Porchlight => 0.52,
            Self::DosMareas => 0.44,
            Self::Halogen => 0.45,
            Self::LampRoom => 0.39,
            Self::Street => 0.3,
            Self::Drums => 0.62,
        }
    }
}

/// A receiver tuned to a station.
pub struct Radio {
    station: Station,
    waves: &'static Waves,
    /// Which song it is, and how far into it and what is said before, in
    /// samples.
    slot: u64,
    at: u64,
    song: Song,
    /// The notes that sound now or soon, from the start of the song.
    notes: Vec<Note>,
    next_bar: u32,
    said: String,
    speaker: Option<Speaker>,
}

impl Radio {
    /// Tunes in at a moment of the time everyone shares, in seconds.
    pub fn tuned(station: Station, seconds: f64, air: &OnAir) -> Self {
        let own_s = seconds.max(0.0) + APART_S * f64::from(station as u8);
        let sample = (own_s * f64::from(RADIO_HZ)) as u64;
        let mut radio = Self {
            station,
            waves: Waves::shared(),
            slot: 0,
            at: 0,
            song: Song::new(station, 0),
            notes: Vec::new(),
            next_bar: 0,
            said: String::new(),
            speaker: None,
        };
        radio.begin(sample / SLOT, air);
        radio.at = sample % SLOT;
        if radio.at < SAYS {
            // A voice cannot be joined halfway without its first half.
            if let Some(speaker) = &mut radio.speaker {
                let _ = speaker.by_ref().take(radio.at as usize).count();
            }
        } else {
            radio.speaker = None;
            let bar = radio.song.bar_at(radio.at - SAYS);
            radio.next_bar = bar.saturating_sub(HELD_BARS);
        }
        radio
    }

    /// The station it is tuned to.
    pub fn station(&self) -> Station {
        self.station
    }

    /// How far through its programme it is, on the time everyone shares, in
    /// seconds.
    pub fn at_s(&self) -> f64 {
        let sample = self.slot * SLOT + self.at;
        sample as f64 / f64::from(RADIO_HZ) - APART_S * f64::from(self.station as u8)
    }

    /// What is being said now, in words, if anything is.
    pub fn said(&self) -> Option<&str> {
        self.speaker.as_ref().map(|_| self.said.as_str())
    }

    fn begin(&mut self, slot: u64, air: &OnAir) {
        self.slot = slot;
        self.at = 0;
        self.song = Song::new(self.station, slot);
        self.notes.clear();
        self.next_bar = 0;
        if matches!(
            self.station,
            Station::Street | Station::Stage | Station::Drums
        ) {
            self.said.clear();
            self.speaker = None;
            return;
        }
        self.said = lines::said(self.station, slot, air);
        let sounds = lines::sounds(&self.said);
        self.speaker = Some(Speaker::new(lines::voice(self.station), &sounds, slot));
    }

    /// Fills `out` with what comes next, from -1 to 1. `air` is what it is
    /// like now, in case something is about to be said.
    pub fn play(&mut self, air: &OnAir, out: &mut [f32]) {
        let mut rest = out;
        while !rest.is_empty() {
            if self.at >= SLOT {
                self.begin(self.slot + 1, air);
            }
            let left = (SLOT - self.at).min(rest.len() as u64) as usize;
            let (now, later) = rest.split_at_mut(left);
            now.fill(0.0);
            self.stretch(now);
            self.at += left as u64;
            rest = later;
        }
    }

    /// Fills a stretch that lies within one slot.
    fn stretch(&mut self, out: &mut [f32]) {
        let until = self.at + out.len() as u64;
        if until > SAYS {
            // The song is `skip` samples into this stretch when it begins.
            let skip = SAYS.saturating_sub(self.at) as usize;
            let from = (self.at + skip as u64) - SAYS;
            let song_until = until - SAYS;
            while self.next_bar < self.song.bars && self.song.bar_from(self.next_bar) < song_until {
                self.notes.extend(self.song.bar(self.next_bar));
                self.next_bar += 1;
            }
            self.notes.retain(|note| note.until() > from);
            if let Some(out) = out.get_mut(skip..) {
                for note in &self.notes {
                    note.play(self.waves, from, out);
                }
                let gain = self.station.gain();
                for sample in out {
                    // Stations press their songs flat to be loud.
                    *sample = (*sample * gain * 1.5).tanh();
                }
            }
        }
        if let Some(speaker) = &mut self.speaker {
            let mut is_over = false;
            for sample in out {
                match speaker.next() {
                    Some(said) => *sample = (*sample + said * SPOKEN).clamp(-1.0, 1.0),
                    None => {
                        is_over = true;
                        break;
                    }
                }
            }
            if is_over {
                self.speaker = None;
            }
        }
    }
}

/// How long is kept for what is said, in samples.
const SAYS: u64 = SAYS_WITHIN_S as u64 * RADIO_HZ as u64;

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: OnAir = OnAir {
        hour: 12.0,
        is_wet: false,
    };

    fn heard(station: Station, from_s: f64, seconds: f32, piece: usize) -> Vec<f32> {
        let mut out = vec![0.0; (seconds * RADIO_HZ as f32) as usize];
        let mut radio = Radio::tuned(station, from_s, &NOON);
        for piece in out.chunks_mut(piece) {
            radio.play(&NOON, piece);
        }
        out
    }

    fn level_db(samples: &[f32]) -> f32 {
        let power = samples.iter().map(|one| one * one).sum::<f32>() / samples.len() as f32;
        10.0 * power.max(1e-9).log10()
    }

    /// When a station's slot of some number begins, in seconds.
    fn slot_s(station: Station, number: u64) -> f64 {
        (number * SLOT) as f64 / f64::from(RADIO_HZ) - APART_S * f64::from(station as u8)
    }

    #[test]
    fn who_tunes_in_late_hears_what_the_others_do() {
        for station in Station::ALL {
            let from_s = slot_s(station, 7) + 20.0;
            let all = heard(station, from_s, 4.0, 800);
            let late = heard(station, from_s + 3.0, 1.0, 333);
            let same = &all[3 * RADIO_HZ as usize..];
            let off = same
                .iter()
                .zip(&late)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f32::max);
            assert!(off < 1e-3, "{station:?} {off}");
        }
    }

    #[test]
    fn stations_are_about_as_loud_as_each_other_and_never_silent() {
        for station in Station::ALL {
            for number in 5..8 {
                let song = heard(station, slot_s(station, number) + 10.0, 82.0, 2_000);
                let db = level_db(&song);
                assert!((-18.5..-14.5).contains(&db), "{station:?} {number}: {db}");
                for (second, part) in song.chunks(RADIO_HZ as usize * 2).enumerate() {
                    let db = level_db(part);
                    assert!(db > -32.0, "{station:?} {number} at {}: {db}", second * 2);
                }
            }
            let talk = heard(station, slot_s(station, 5) + 0.3, 5.0, 2_000);
            let db = level_db(&talk);
            assert!((-24.0..-14.0).contains(&db), "{station:?} talks at {db}");
        }
    }

    #[test]
    fn who_plays_on_the_street_is_as_loud_and_waits_between_its_songs() {
        let [street, stage, drums] = [Station::Street, Station::Stage, Station::Drums];
        assert!(
            [street, stage, drums]
                .iter()
                .all(|it| !Station::ALL.contains(it))
        );
        for (station, number) in [
            (street, 5),
            (street, 6),
            (street, 7),
            (street, 8),
            (stage, 5),
            (drums, 5),
            (drums, 6),
        ] {
            let begins_s = slot_s(station, number);
            let waits = heard(station, begins_s, 9.9, 2_000);
            assert!(waits.iter().all(|sample| *sample == 0.0));
            let song = heard(station, begins_s + 10.0, 82.0, 2_000);
            let db = level_db(&song);
            assert!((-18.5..-14.5).contains(&db), "{number}: {db}");
            for (second, part) in song.chunks(RADIO_HZ as usize * 2).enumerate() {
                let db = level_db(part);
                assert!(db > -32.0, "{number} at {}: {db}", second * 2);
            }
        }
    }

    #[test]
    fn songs_differ_and_follow_one_another() {
        let station = Station::Halogen;
        let one = heard(station, slot_s(station, 3) + 30.0, 1.0, 800);
        let other = heard(station, slot_s(station, 4) + 30.0, 1.0, 800);
        assert_ne!(one, other);
        // Over the end of one song and into what is said before the next.
        let mut radio = Radio::tuned(station, slot_s(station, 4) - 1.0, &NOON);
        assert_eq!(radio.said(), None);
        radio.play(&NOON, &mut vec![0.0; RADIO_HZ as usize * 2]);
        assert!(radio.said().unwrap().starts_with("This is Halogen."));
        radio.play(&NOON, &mut vec![0.0; RADIO_HZ as usize * 10]);
        assert_eq!(radio.said(), None);
    }
}
