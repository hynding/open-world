//! What a player keeps of what they saw: pictures, moments and the shots of the film they
//! are making of them, in a store of the client's own.
//!
//! A store answers when it can, so everything here is asked for and taken up later. Without a
//! store all of it is kept until the game is left.

use super::shot::{Angle, Blur, Lens, Pace, Shot};
use super::take::Take;
use ow_math::DVec3;
use ow_port_storage::{StorageError, StoragePort, StorageRequestId};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::Arc;

/// The most pictures, moments and shots there are at once.
pub(crate) const MOST_PICTURES: usize = 60;
pub(crate) const MOST_MOMENTS: usize = 12;
pub(crate) const MOST_SHOTS: usize = 24;
/// The first line of the list of everything, with the version of its format.
const HEAD: &str = "open-world album 1";
const INDEX: &str = "studio/index";
/// How many pictures and moments that lie in the store are held in memory as well.
const HELD: usize = 6;

/// A picture that is kept.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Picture {
    pub(crate) number: u32,
    /// Where and when it is from, in one line.
    pub(crate) words: String,
    /// What it is called as a file, without an ending.
    pub(crate) name: String,
}

/// A moment that is kept.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Moment {
    pub(crate) number: u32,
    pub(crate) seconds: f64,
    pub(crate) words: String,
}

/// What a request to the store was about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum About {
    Index,
    Picture(u32),
    Moment(u32),
    Written,
}

/// Whether the list of what is kept has been read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stands {
    Unread,
    Reading,
    Read,
}

/// Something to be kept once the list has been read.
#[derive(Debug)]
enum Waiting {
    Picture(String, String, Vec<u8>),
    Moment(String, Take),
}

/// The player's pictures, moments and film.
pub(crate) struct Album {
    store: Option<Box<dyn StoragePort>>,
    stands: Stands,
    pictures: Vec<Picture>,
    moments: Vec<Moment>,
    shots: Vec<Shot>,
    /// The number the next thing kept gets. None is given out twice.
    next: u32,
    /// The files of pictures, and moments, that are in memory.
    files: BTreeMap<u32, Arc<Vec<u8>>>,
    takes: BTreeMap<u32, Arc<Take>>,
    /// What was tried and could not be read.
    lost: Vec<u32>,
    asked: HashMap<StorageRequestId, About>,
    waiting: Vec<Waiting>,
    problem: Option<String>,
    news: Vec<String>,
}

impl Default for Album {
    fn default() -> Self {
        Self::new(None)
    }
}

fn path_of(about: About) -> String {
    match about {
        About::Picture(number) => format!("studio/picture-{number}.jpg"),
        About::Moment(number) => format!("studio/moment-{number}.take"),
        About::Index | About::Written => INDEX.to_owned(),
    }
}

/// Words that take one line and are not too many of them.
fn one_line(words: &str) -> String {
    let plain = words.chars().filter(|letter| !letter.is_control());
    plain.take(120).collect()
}

impl Album {
    pub(crate) fn new(store: Option<Box<dyn StoragePort>>) -> Self {
        let stands = if store.is_some() {
            Stands::Unread
        } else {
            Stands::Read
        };
        Self {
            store,
            stands,
            pictures: Vec::new(),
            moments: Vec::new(),
            shots: Vec::new(),
            next: 1,
            files: BTreeMap::new(),
            takes: BTreeMap::new(),
            lost: Vec::new(),
            asked: HashMap::new(),
            waiting: Vec::new(),
            problem: None,
            news: Vec::new(),
        }
    }

    pub(crate) fn pictures(&self) -> &[Picture] {
        &self.pictures
    }

    pub(crate) fn moments(&self) -> &[Moment] {
        &self.moments
    }

    pub(crate) fn shots(&self) -> &[Shot] {
        &self.shots
    }

    /// Why something could not be kept or read, once.
    pub(crate) fn take_problem(&mut self) -> Option<String> {
        self.problem.take()
    }

    /// What there is to tell the log since this was last asked.
    pub(crate) fn take_news(&mut self) -> Vec<String> {
        std::mem::take(&mut self.news)
    }

    fn read(&mut self, about: About) {
        if let Some(store) = &mut self.store
            && !self.asked.values().any(|asked| *asked == about)
        {
            let id = store.read(&path_of(about));
            self.asked.insert(id, about);
        }
    }

    fn write(&mut self, about: About, bytes: Vec<u8>) {
        if let Some(store) = &mut self.store {
            let id = store.write(&path_of(about), bytes);
            self.asked.insert(id, About::Written);
        }
    }

    /// Takes up what the store has answered.
    pub(crate) fn step(&mut self) {
        if self.stands == Stands::Unread {
            self.stands = Stands::Reading;
            self.read(About::Index);
        }
        let Some(store) = &mut self.store else {
            return;
        };
        for answer in store.poll() {
            let about = self.asked.remove(&answer.id);
            match (about, answer.result) {
                (Some(About::Index), result) => self.take_index(result),
                (Some(About::Picture(number)), Ok(bytes)) => {
                    self.files.insert(number, Arc::new(bytes));
                }
                (Some(About::Moment(number)), Ok(bytes)) => match Take::decode(&bytes) {
                    Ok(take) => {
                        self.takes.insert(number, Arc::new(take));
                    }
                    Err(error) => self.lose(number, &error.to_string()),
                },
                (Some(About::Picture(number) | About::Moment(number)), Err(error)) => {
                    self.lose(number, &error.to_string());
                }
                (Some(About::Written), Err(error)) => {
                    self.problem = Some(format!("This could not be kept: {error}"));
                }
                (Some(About::Written) | None, _) => {}
            }
        }
    }

    fn lose(&mut self, number: u32, why: &str) {
        self.lost.push(number);
        self.problem = Some(format!("This cannot be read: {why}"));
    }

    fn take_index(&mut self, result: Result<Vec<u8>, StorageError>) {
        self.stands = Stands::Read;
        match result {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                if text.lines().next() == Some(HEAD) {
                    self.read_lines(&text);
                    self.news.push(format!(
                        "{} pictures, {} moments and {} shots are kept",
                        self.pictures.len(),
                        self.moments.len(),
                        self.shots.len()
                    ));
                } else {
                    // Written by another build: nothing of it is written over.
                    self.store = None;
                    self.problem =
                        Some("The pictures kept before are of another version".to_owned());
                }
            }
            Err(StorageError::NotFound(_)) => {}
            Err(error) => {
                self.store = None;
                self.problem = Some(format!("The pictures kept before cannot be read: {error}"));
            }
        }
        for waiting in std::mem::take(&mut self.waiting) {
            match waiting {
                Waiting::Picture(words, name, jpeg) => {
                    self.keep_picture(&words, &name, jpeg);
                }
                Waiting::Moment(words, take) => {
                    self.keep_moment(&words, take);
                }
            }
        }
    }

    fn read_lines(&mut self, text: &str) {
        for line in text.lines().skip(1) {
            let mut parts = line.split('\t');
            let kind = parts.next().unwrap_or("");
            let rest: Vec<&str> = parts.collect();
            match (kind, rest.as_slice()) {
                ("next", [next]) => self.next = self.next.max(next.parse().unwrap_or(1)),
                ("picture", [number, name, words]) => {
                    if let Ok(number) = number.parse() {
                        self.pictures.push(Picture {
                            number,
                            words: (*words).to_owned(),
                            name: (*name).to_owned(),
                        });
                    }
                }
                ("moment", [number, seconds, words]) => {
                    if let (Ok(number), Ok(seconds)) = (number.parse(), seconds.parse::<f64>())
                        && seconds.is_finite()
                    {
                        self.moments.push(Moment {
                            number,
                            seconds: seconds.max(0.0),
                            words: (*words).to_owned(),
                        });
                    }
                }
                ("shot", rest) => self.shots.extend(shot_of(rest)),
                _ => {}
            }
        }
        let numbers = (self.pictures.iter().map(|it| it.number))
            .chain(self.moments.iter().map(|it| it.number));
        self.next = numbers.fold(self.next, |next, number| next.max(number.saturating_add(1)));
        let moments = &self.moments;
        self.shots
            .retain(|shot| moments.iter().any(|it| it.number == shot.moment));
        self.shots.truncate(MOST_SHOTS);
    }

    fn write_index(&mut self) {
        let mut text = format!("{HEAD}\nnext\t{}\n", self.next);
        for Picture {
            number,
            words,
            name,
        } in &self.pictures
        {
            let _ = writeln!(text, "picture\t{number}\t{name}\t{words}");
        }
        for Moment {
            number,
            seconds,
            words,
        } in &self.moments
        {
            let _ = writeln!(text, "moment\t{number}\t{seconds:.2}\t{words}");
        }
        for shot in &self.shots {
            let _ = writeln!(text, "{}", shot_line(shot));
        }
        self.write(About::Index, text.into_bytes());
    }

    fn number(&mut self) -> u32 {
        let number = self.next;
        self.next = self.next.saturating_add(1);
        number
    }

    /// Whether another picture can be kept.
    pub(crate) fn has_room_for_pictures(&self) -> bool {
        self.pictures.len() < MOST_PICTURES
    }

    /// Whether another moment can be kept.
    pub(crate) fn has_room_for_moments(&self) -> bool {
        self.moments.len() < MOST_MOMENTS
    }

    /// Keeps a picture, the bytes of a JPEG file. Returns its number once it is in the list;
    /// before the list has been read it waits.
    pub(crate) fn keep_picture(&mut self, words: &str, name: &str, jpeg: Vec<u8>) -> Option<u32> {
        if self.stands != Stands::Read {
            let waiting = Waiting::Picture(words.to_owned(), name.to_owned(), jpeg);
            self.waiting.push(waiting);
            return None;
        }
        if !self.has_room_for_pictures() {
            self.problem = Some("There is no room for more pictures".to_owned());
            return None;
        }
        let number = self.number();
        self.pictures.push(Picture {
            number,
            words: one_line(words),
            name: one_line(name),
        });
        self.write(About::Picture(number), jpeg.clone());
        self.files.insert(number, Arc::new(jpeg));
        self.write_index();
        self.hold_few(number);
        Some(number)
    }

    /// Keeps a moment, as [`Album::keep_picture`] does a picture.
    pub(crate) fn keep_moment(&mut self, words: &str, take: Take) -> Option<u32> {
        if self.stands != Stands::Read {
            self.waiting.push(Waiting::Moment(words.to_owned(), take));
            return None;
        }
        if !self.has_room_for_moments() {
            self.problem = Some("There is no room for more moments".to_owned());
            return None;
        }
        let number = self.number();
        self.moments.push(Moment {
            number,
            seconds: take.seconds,
            words: one_line(words),
        });
        let bytes = take.encode();
        self.news.push(format!(
            "{:.1} seconds are kept in {} bytes",
            take.seconds,
            bytes.len()
        ));
        self.write(About::Moment(number), bytes);
        self.takes.insert(number, Arc::new(take));
        self.write_index();
        self.hold_few(number);
        Some(number)
    }

    /// Lets go of what the store has as well, apart from the few last used.
    fn hold_few(&mut self, used: u32) {
        if self.store.is_none() {
            return;
        }
        // The film may need several moments one after another.
        let of_film = |number: &u32| self.shots.iter().any(|shot| shot.moment == *number);
        while self.files.len() > HELD {
            let first = self.files.keys().copied().find(|number| *number != used);
            let Some(first) = first else { break };
            self.files.remove(&first);
        }
        while self.takes.len() > HELD {
            let first =
                (self.takes.keys().copied()).find(|number| *number != used && !of_film(number));
            let Some(first) = first else { break };
            self.takes.remove(&first);
        }
    }

    /// The file of a picture, once the store has given it.
    pub(crate) fn file(&mut self, number: u32) -> Option<Arc<Vec<u8>>> {
        let held = self.files.get(&number).cloned();
        if held.is_none() && !self.lost.contains(&number) {
            self.read(About::Picture(number));
        }
        self.hold_few(number);
        held
    }

    /// A moment, once the store has given it.
    pub(crate) fn take(&mut self, number: u32) -> Option<Arc<Take>> {
        let held = self.takes.get(&number).cloned();
        if held.is_none() && !self.lost.contains(&number) {
            self.read(About::Moment(number));
        }
        self.hold_few(number);
        held
    }

    /// Whether a picture or a moment was asked for and cannot be read.
    pub(crate) fn is_lost(&self, number: u32) -> bool {
        self.lost.contains(&number)
    }

    /// Throws a picture away.
    pub(crate) fn drop_picture(&mut self, number: u32) {
        self.pictures.retain(|it| it.number != number);
        self.files.remove(&number);
        // A store has no way to take a file out, so nothing is left in it.
        self.write(About::Picture(number), Vec::new());
        self.write_index();
    }

    /// Throws a moment away, and the shots cut from it.
    pub(crate) fn drop_moment(&mut self, number: u32) {
        self.moments.retain(|it| it.number != number);
        self.shots.retain(|shot| shot.moment != number);
        self.takes.remove(&number);
        self.write(About::Moment(number), Vec::new());
        self.write_index();
    }

    /// Changes the film.
    pub(crate) fn cut(&mut self, change: impl FnOnce(&mut Vec<Shot>)) {
        change(&mut self.shots);
        self.shots.truncate(MOST_SHOTS);
        self.write_index();
    }

    /// How long the film is, in seconds.
    pub(crate) fn film_s(&self) -> f64 {
        self.shots.iter().map(Shot::seconds).sum()
    }
}

fn shot_line(shot: &Shot) -> String {
    let stand = shot.stand.map_or("-".to_owned(), |at| {
        format!("{:.3} {:.3} {:.3}", at.x, at.y, at.z)
    });
    format!(
        "shot\t{}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.3}\t{stand}",
        shot.moment,
        shot.from_s,
        shot.until_s,
        shot.angle.name(),
        shot.pace.name(),
        shot.blur.name(),
        shot.lens.name(),
        shot.turn_rad,
        shot.pitch_rad,
        shot.away_m
    )
}

fn shot_of(parts: &[&str]) -> Option<Shot> {
    let [
        moment,
        from,
        until,
        angle,
        pace,
        blur,
        lens,
        turn,
        pitch,
        away,
        stand,
    ] = parts
    else {
        return None;
    };
    let number = |text: &str| text.parse().ok().filter(|it: &f64| it.is_finite());
    let stand: Option<Vec<f64>> = stand.split(' ').map(number).collect();
    let (from_s, until_s) = (number(from)?.max(0.0), number(until)?);
    if until_s <= from_s {
        return None;
    }
    Some(Shot {
        moment: moment.parse().ok()?,
        from_s,
        until_s,
        // Another build may know more ways than this one.
        angle: Angle::named(angle).unwrap_or_default(),
        pace: Pace::named(pace).unwrap_or_default(),
        blur: Blur::named(blur).unwrap_or_default(),
        lens: Lens::named(lens).unwrap_or_default(),
        turn_rad: number(turn)?,
        pitch_rad: number(pitch)?,
        away_m: number(away)?.clamp(1.0, 40.0),
        stand: stand.and_then(|at| match at.as_slice() {
            [x, y, z] => Some(DVec3::new(*x, *y, *z)),
            _ => None,
        }),
    })
}
