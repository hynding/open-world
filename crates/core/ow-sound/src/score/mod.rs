//! Music of the world's own that follows what happens.
//!
//! Nothing of it is a recording, or is taken from one: it is written bar by bar as it is played.
//! [`Score::follow`] says what happens, and the music turns to that at the next bar, or at the
//! next beat where it cannot wait. Most of the time there is none at all: while nothing happens
//! a slow piece of two minutes comes every few minutes, and rests lie between all others but
//! those of a chase.

mod hall;
mod pieces;
mod voices;

use crate::radio::RADIO_HZ;
use hall::Hall;
use ow_math::SeededRng;
use pieces::{BEATS, Piece};
use voices::{Note, Turns};

/// Samples a second of a [`Score`], on each of its two sides. There is nothing over 12 kHz in
/// its instruments that would be missed.
pub const SCORE_HZ: u32 = RADIO_HZ;
/// How long it is quiet before the first piece when things have calmed down: the least and the
/// most, in seconds.
const FIRST_REST_S: (f64, f64) = (35.0, 75.0);
/// How long the hall still sounds after the last note, in seconds.
const RINGS_S: f64 = 3.0;
/// How loud all of it is, and how far it is pressed at its loudest.
const GAIN: f32 = 0.9;

/// What is the matter with the player, as music has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mood {
    /// No music.
    #[default]
    Still,
    /// Nothing happens.
    Calm,
    /// Something may come: they are looked for, or are badly hurt.
    Wary,
    /// They are hunted.
    Chase,
    /// They are in the air by themselves.
    Soaring,
    /// They are about something they have been asked to do.
    Task,
    /// The ground shakes, or what stands on it comes down.
    Peril,
}

impl Mood {
    /// Every mood.
    pub const ALL: [Self; 7] = [
        Self::Still,
        Self::Calm,
        Self::Wary,
        Self::Chase,
        Self::Soaring,
        Self::Task,
        Self::Peril,
    ];

    /// What its music is like, in words, for who cannot hear it. Silence has none.
    pub fn caption(self) -> Option<&'static str> {
        match self {
            Self::Still => None,
            Self::Calm => Some("quiet music"),
            Self::Wary => Some("uneasy music"),
            Self::Chase => Some("music of a chase"),
            Self::Soaring => Some("soaring music"),
            Self::Task => Some("music with a steady beat"),
            Self::Peril => Some("threatening music"),
        }
    }

    /// Whether it breaks into what is played without waiting for the end of a bar.
    fn breaks_in(self) -> bool {
        matches!(self, Self::Still | Self::Chase | Self::Peril)
    }
}

/// How something turns out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Turn {
    /// It went well.
    Won,
    /// It is over, for good or ill.
    Over,
    /// It did not go well.
    Lost,
    /// The player is down.
    Down,
}

/// What the music is to follow.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Follows {
    /// What is the matter.
    pub mood: Mood,
    /// How hard it presses, 0 to 1.
    pub push: f32,
    /// Whether it is dark out, which makes what is calm a little sad.
    pub is_dark: bool,
}

/// Plays the music. See the module.
pub struct Score {
    turns: &'static Turns,
    hall: Hall,
    follows: Follows,
    /// What is played, which bar of it comes next, and the sample that begins at.
    mood: Mood,
    piece: Piece,
    bar: u32,
    next: u64,
    /// Where the beats of the bar that is played are counted from, in samples.
    bar_from: u64,
    /// Whether nothing of the piece is played before `next`.
    rests: bool,
    /// The sample until which an end is played, which is not broken into.
    ends_at: u64,
    /// The samples played so far.
    at: u64,
    /// The sample from which on nothing is heard any more, if nothing comes.
    quiet_from: u64,
    /// Whether the hall is empty.
    is_hushed: bool,
    notes: Vec<Note>,
    /// How many pieces there have been.
    pieces: u64,
    rng: SeededRng,
}

impl Score {
    /// Music that is not playing yet. Another `seed` is other music.
    pub fn new(seed: u64) -> Self {
        Self {
            turns: Turns::shared(),
            hall: Hall::new(),
            follows: Follows::default(),
            mood: Mood::Still,
            piece: Piece::new(Mood::Still, false, seed),
            bar: 0,
            next: u64::MAX,
            bar_from: 0,
            rests: true,
            ends_at: 0,
            at: 0,
            quiet_from: 0,
            is_hushed: true,
            notes: Vec::new(),
            pieces: seed,
            rng: SeededRng::new(seed),
        }
    }

    /// Says what happens now.
    pub fn follow(&mut self, follows: Follows) {
        self.follows = Follows {
            push: if follows.push.is_finite() {
                follows.push.clamp(0.0, 1.0)
            } else {
                0.0
            },
            ..follows
        };
        if self.mood == follows.mood {
            return;
        }
        if follows.mood == Mood::Still {
            self.cut(self.at);
            self.ends_at = self.at;
            self.begin(Mood::Still, self.at);
        } else if self.is_ending() {
            // It is heard out.
        } else if self.rests {
            self.begin(follows.mood, self.at);
        } else if follows.mood.breaks_in() {
            let beat = self.piece.beat();
            let beats = (self.at.saturating_sub(self.bar_from) as f64 / beat).ceil();
            let at = (self.bar_from + (beats * beat) as u64).max(self.at);
            self.cut(at);
            self.begin(follows.mood, at);
        }
    }

    /// Plays how something turned out, in place of what is played. What was played before begins
    /// anew after it.
    pub fn strike(&mut self, turn: Turn) {
        self.cut(self.at);
        let lasts_s = pieces::turn(turn, self.at, &mut self.notes);
        self.ends_at = self.at + samples(lasts_s);
        self.quiet_from = self.ends_at;
        self.begin(self.follows.mood, self.ends_at);
    }

    fn is_ending(&self) -> bool {
        self.at < self.ends_at
    }

    /// What is played now: [`Mood::Still`] in a rest.
    pub fn plays(&self) -> Mood {
        if self.rests || self.is_ending() || self.bar == 0 {
            Mood::Still
        } else {
            self.mood
        }
    }

    /// Whether nothing is heard, and nothing will be at once.
    pub fn is_silent(&self) -> bool {
        self.rests && self.next > self.at && self.at >= self.quiet_from
    }

    /// Lets time pass while it is silent, in seconds, which costs nothing.
    pub fn wait(&mut self, seconds: f64) {
        if !self.is_silent() || !seconds.is_finite() {
            return;
        }
        // What is left in the hall is too faint to be heard, and is not to be when it goes on.
        if !self.is_hushed {
            self.is_hushed = true;
            self.notes.clear();
            self.hall.hush();
        }
        self.at = (self.at + samples(seconds.max(0.0))).min(self.next);
    }

    /// Hushes every note from sample `at` on.
    fn cut(&mut self, at: u64) {
        self.notes.retain(|note| note.from < at);
        for note in &mut self.notes {
            note.cut = Some(note.cut.map_or(at, |cut| cut.min(at)));
        }
    }

    fn begin(&mut self, mood: Mood, at: u64) {
        self.pieces += 1;
        self.mood = mood;
        self.piece = Piece::new(mood, self.follows.is_dark, self.pieces);
        self.bar = 0;
        self.bar_from = at;
        self.rests = matches!(mood, Mood::Still | Mood::Calm);
        self.next = match mood {
            Mood::Still => u64::MAX,
            Mood::Calm => at + samples(self.rng.range(FIRST_REST_S.0, FIRST_REST_S.1)),
            _ => at,
        };
    }

    /// Writes what comes at the next bar.
    fn write(&mut self) {
        let at = self.next;
        if self.mood != self.follows.mood {
            self.cut(at);
            let ends_s = if self.rests || self.bar == 0 {
                0.0
            } else {
                self.piece.end(at, &mut self.notes)
            };
            self.ends_at = at + samples(ends_s);
            self.begin(self.follows.mood, self.ends_at);
            return;
        }
        if self.bar >= self.piece.bars {
            let (least, most) = self.piece.rests_s;
            self.pieces += 1;
            self.piece = Piece::new(self.mood, self.follows.is_dark, self.pieces);
            self.bar = 0;
            self.rests = most > 0.0;
            if self.rests {
                self.next = at + samples(self.rng.range(least, most));
                return;
            }
        }
        self.rests = false;
        self.bar_from = at;
        let push = self.follows.push;
        self.piece.bar(self.bar, at, push, &mut self.notes);
        self.bar += 1;
        self.next = at + (self.piece.beat() * f64::from(BEATS)) as u64;
    }

    /// Fills `out` with what comes next, from -1 to 1: the left side and the right one of each
    /// sample.
    pub fn play(&mut self, out: &mut [[f32; 2]]) {
        out.fill([0.0; 2]);
        self.is_hushed = false;
        let until = self.at.saturating_add(out.len() as u64);
        while self.next < until {
            self.write();
        }
        for note in &self.notes {
            note.play(self.turns, self.at, out);
        }
        if let Some(last) = self.notes.iter().map(Note::until).max() {
            self.quiet_from = last + samples(RINGS_S);
        }
        self.at = until;
        self.notes.retain(|note| note.until() > until);
        self.hall.fill(out);
        for sample in out.iter_mut().flatten() {
            *sample = pressed(*sample * GAIN);
        }
    }
}

/// As `tanh` has it, which takes many times as long: the same to a hundred thousandth for all
/// that is not pressed hard, and to a thousandth or two for that.
fn pressed(loud: f32) -> f32 {
    let two = loud * loud;
    let of = loud * (945.0 + two * (105.0 + two));
    (of / (945.0 + two * (420.0 + two * 15.0))).clamp(-1.0, 1.0)
}

fn samples(seconds: f64) -> u64 {
    (seconds * f64::from(SCORE_HZ)) as u64
}

#[cfg(test)]
mod tests;
