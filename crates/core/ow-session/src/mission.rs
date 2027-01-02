//! The missions someone has been through and the one they are on, as a save
//! and a neighbouring server are told of them.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most missions someone may be said to have been through.
const MAX_DONE: usize = 512;
/// The most words, things and people one mission may be said to have.
const MAX_LISTED: usize = 256;
/// The least bytes of a mission someone has been through, of a word that was
/// noted, of a thing that was picked up, of one of the people and of a place
/// they are on their way to.
const DONE_BYTES: usize = 2;
const WORD_BYTES: usize = 1;
const THING_BYTES: usize = 1;
const MEMBER_BYTES: usize = 4;
const WAY_BYTES: usize = 16;

/// Where somebody stands and which way they face.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KeptPlace {
    /// Latitude in radians.
    pub latitude_rad: f64,
    /// Longitude in radians.
    pub longitude_rad: f64,
    /// Height in metres above the ellipsoid.
    pub height_m: f64,
    /// The compass direction they face, in radians.
    pub heading_rad: f64,
}

impl KeptPlace {
    fn is_sound(&self) -> bool {
        is_on_the_globe(self.latitude_rad, self.longitude_rad)
            && self.height_m.is_finite()
            && self.heading_rad.is_finite()
    }

    fn write(&self, to: &mut ByteWriter) {
        for value in [
            self.latitude_rad,
            self.longitude_rad,
            self.height_m,
            self.heading_rad,
        ] {
            to.f64(value);
        }
    }

    fn read(from: &mut ByteReader<'_>) -> Result<Self, WireError> {
        Ok(Self {
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            height_m: from.f64()?,
            heading_rad: from.f64()?,
        })
    }
}

fn is_on_the_globe(latitude_rad: f64, longitude_rad: f64) -> bool {
    latitude_rad.abs() <= std::f64::consts::FRAC_PI_2 && longitude_rad.abs() <= std::f64::consts::PI
}

/// How somebody in a mission is where they stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeptPose {
    /// Standing.
    #[default]
    Stands,
    /// Dancing.
    Dances,
}

impl KeptPose {
    const ALL: [Self; 2] = [Self::Stands, Self::Dances];
}

/// Somebody who has a part in a mission.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptMember {
    /// Where they are; `None` while they are not in the world.
    pub place: Option<KeptPlace>,
    /// Whether they go along with whoever is on the mission.
    pub follows: bool,
    /// How they are once they are where they are to be.
    pub pose: KeptPose,
    /// The places they are on their way to, a latitude and a longitude in
    /// radians each, the next first.
    pub way: Vec<(f64, f64)>,
}

/// A mission someone is on, and where they go on from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptMission {
    /// The word the mission is known by.
    pub id: String,
    /// What tells the mission from another of its name, or from itself as it
    /// was before it was changed.
    pub course: u32,
    /// The number of this going through it: the same for all who are on it together, and for
    /// nobody else. 0 where that was not written down.
    pub run: u64,
    /// The step, counted from 0.
    pub step: u32,
    /// What was noted by then.
    pub marks: Vec<String>,
    /// Which of its things had been picked up.
    pub taken: Vec<u32>,
    /// Where the player was then.
    pub place: KeptPlace,
    /// Its people, in the order of its cast.
    pub cast: Vec<KeptMember>,
}

/// A mission someone has been through.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptDone {
    /// The word the mission is known by.
    pub id: String,
    /// The word of how it ended.
    pub ending: String,
    /// What was noted by then, for later missions to ask about.
    pub notes: Vec<String>,
}

/// What is kept of someone's missions.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptMissions {
    /// Each they have been through.
    pub done: Vec<KeptDone>,
    /// The one they are on.
    pub on: Option<KeptMission>,
}

/// How much of someone's missions was written down when they were.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Written {
    /// Whether what was noted in those they have been through was.
    pub(crate) has_notes: bool,
    /// Whether the number of the going through the one they are on was.
    pub(crate) has_runs: bool,
}

impl Written {
    /// All there is.
    pub(crate) const NOW: Self = Self {
        has_notes: true,
        has_runs: true,
    };
}

/// As many of a list as are written.
fn some_of<T>(list: &[T], most: usize) -> &[T] {
    &list[..list.len().min(most)]
}

fn write_words(to: &mut ByteWriter, words: &[String]) {
    let words = some_of(words, MAX_LISTED);
    to.varint(words.len() as u64);
    for word in words {
        to.string(word);
    }
}

/// Words that were noted; `None` for more than there can be.
fn read_words(from: &mut ByteReader<'_>) -> Result<Option<Vec<String>>, WireError> {
    let Some(count) = listed(from, WORD_BYTES, MAX_LISTED)? else {
        return Ok(None);
    };
    let mut words = Vec::with_capacity(count);
    for _ in 0..count {
        words.push(from.string()?.to_owned());
    }
    Ok(Some(words))
}

/// Writes someone's missions.
pub(crate) fn write_missions(to: &mut ByteWriter, missions: &KeptMissions) {
    let done = some_of(&missions.done, MAX_DONE);
    to.varint(done.len() as u64);
    for it in done {
        to.string(&it.id);
        to.string(&it.ending);
        write_words(to, &it.notes);
    }
    to.u8(u8::from(missions.on.is_some()));
    let Some(on) = &missions.on else {
        return;
    };
    to.string(&on.id);
    to.u32(on.course);
    to.u64(on.run);
    to.varint(u64::from(on.step));
    write_words(to, &on.marks);
    let taken = some_of(&on.taken, MAX_LISTED);
    to.varint(taken.len() as u64);
    for thing in taken {
        to.varint(u64::from(*thing));
    }
    on.place.write(to);
    let cast = some_of(&on.cast, MAX_LISTED);
    to.varint(cast.len() as u64);
    for member in cast {
        to.u8(u8::from(member.place.is_some()));
        if let Some(place) = &member.place {
            place.write(to);
        }
        to.u8(u8::from(member.follows));
        to.u8(member.pose as u8);
        let way = some_of(&member.way, MAX_LISTED);
        to.varint(way.len() as u64);
        for (latitude_rad, longitude_rad) in way {
            to.f64(*latitude_rad);
            to.f64(*longitude_rad);
        }
    }
}

/// How many of something there are; `None` where there cannot be so many.
fn listed(
    from: &mut ByteReader<'_>,
    least_bytes: usize,
    most: usize,
) -> Result<Option<usize>, WireError> {
    let count = from.count(least_bytes)?;
    Ok((count <= most).then_some(count))
}

/// Yes or no; `None` for neither.
fn yes(from: &mut ByteReader<'_>) -> Result<Option<bool>, WireError> {
    Ok(match from.u8()? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    })
}

/// Reads someone's missions: `None` inside when the bytes read but say
/// something that cannot be.
pub(crate) fn read_missions(
    from: &mut ByteReader<'_>,
    written: Written,
) -> Result<Option<KeptMissions>, WireError> {
    let Some(count) = listed(from, DONE_BYTES, MAX_DONE)? else {
        return Ok(None);
    };
    let mut done = Vec::with_capacity(count);
    for _ in 0..count {
        let (id, ending) = (from.string()?.to_owned(), from.string()?.to_owned());
        let notes = if written.has_notes {
            let Some(notes) = read_words(from)? else {
                return Ok(None);
            };
            notes
        } else {
            Vec::new()
        };
        done.push(KeptDone { id, ending, notes });
    }
    let Some(is_on) = yes(from)? else {
        return Ok(None);
    };
    if !is_on {
        return Ok(Some(KeptMissions { done, on: None }));
    }
    let id = from.string()?.to_owned();
    let course = from.u32()?;
    let run = if written.has_runs { from.u64()? } else { 0 };
    let Ok(step) = u32::try_from(from.varint()?) else {
        return Ok(None);
    };
    let Some(marks) = read_words(from)? else {
        return Ok(None);
    };
    let Some(count) = listed(from, THING_BYTES, MAX_LISTED)? else {
        return Ok(None);
    };
    let mut taken = Vec::with_capacity(count);
    for _ in 0..count {
        let Ok(thing) = u32::try_from(from.varint()?) else {
            return Ok(None);
        };
        taken.push(thing);
    }
    let place = KeptPlace::read(from)?;
    if !place.is_sound() {
        return Ok(None);
    }
    let Some(count) = listed(from, MEMBER_BYTES, MAX_LISTED)? else {
        return Ok(None);
    };
    let mut cast = Vec::with_capacity(count);
    for _ in 0..count {
        let place = match yes(from)? {
            Some(true) => Some(KeptPlace::read(from)?),
            Some(false) => None,
            None => return Ok(None),
        };
        let (Some(follows), Some(pose)) = (
            yes(from)?,
            KeptPose::ALL.get(usize::from(from.u8()?)).copied(),
        ) else {
            return Ok(None);
        };
        let Some(count) = listed(from, WAY_BYTES, MAX_LISTED)? else {
            return Ok(None);
        };
        let mut way = Vec::with_capacity(count);
        for _ in 0..count {
            way.push((from.f64()?, from.f64()?));
        }
        let is_sound = place.is_none_or(|place| place.is_sound())
            && way
                .iter()
                .all(|(north, east)| is_on_the_globe(*north, *east));
        if !is_sound {
            return Ok(None);
        }
        cast.push(KeptMember {
            place,
            follows,
            pose,
            way,
        });
    }
    Ok(Some(KeptMissions {
        done,
        on: Some(KeptMission {
            id,
            course,
            run,
            step,
            marks,
            taken,
            place,
            cast,
        }),
    }))
}

#[cfg(test)]
pub(crate) fn example() -> KeptMissions {
    let place = KeptPlace {
        latitude_rad: 0.59,
        longitude_rad: -2.07,
        height_m: 12.0,
        heading_rad: 1.5,
    };
    KeptMissions {
        done: vec![KeptDone {
            id: "ring".to_owned(),
            ending: "returned".to_owned(),
            notes: vec!["kind".to_owned()],
        }],
        on: Some(KeptMission {
            id: "audition".to_owned(),
            course: 77,
            run: 0xA1B2_C3D4_E5F6,
            step: 3,
            marks: vec!["kind".to_owned()],
            taken: vec![0],
            place,
            cast: vec![
                KeptMember {
                    place: Some(place),
                    follows: true,
                    pose: KeptPose::Stands,
                    way: Vec::new(),
                },
                KeptMember {
                    place: None,
                    follows: false,
                    pose: KeptPose::Dances,
                    way: vec![(0.591, -2.071)],
                },
            ],
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn through(missions: &KeptMissions) -> Option<KeptMissions> {
        let mut to = ByteWriter::new();
        write_missions(&mut to, missions);
        read_missions(&mut ByteReader::new(&to.into_bytes()), Written::NOW).unwrap()
    }

    #[test]
    fn missions_come_through_as_they_were() {
        assert_eq!(through(&example()), Some(example()));
        assert_eq!(
            through(&KeptMissions::default()),
            Some(KeptMissions::default())
        );
    }

    #[test]
    fn missions_from_before_notes_were_kept_are_read() {
        let mut to = ByteWriter::new();
        to.varint(1);
        to.string("ring");
        to.string("returned");
        to.u8(0);
        let read =
            read_missions(&mut ByteReader::new(&to.into_bytes()), Written::default()).unwrap();
        let done = read.unwrap().done;
        assert_eq!((done.len(), done[0].ending.as_str()), (1, "returned"));
        assert!(done[0].notes.is_empty());
    }

    #[test]
    fn a_mission_from_before_its_runs_had_numbers_is_read() {
        let mut to = ByteWriter::new();
        write_missions(&mut to, &example());
        let mut bytes = to.into_bytes();
        let mut before = example();
        if let Some(on) = &mut before.on {
            let number = on.run.to_le_bytes();
            let at = bytes.windows(8).position(|it| it == number).unwrap();
            bytes.drain(at..at + 8);
            on.run = 0;
        }
        let written = Written {
            has_notes: true,
            has_runs: false,
        };
        let read = read_missions(&mut ByteReader::new(&bytes), written).unwrap();
        assert_eq!(read, Some(before));
    }

    #[test]
    fn a_place_that_is_nowhere_is_refused() {
        let mut bad = example();
        if let Some(on) = &mut bad.on {
            on.place.latitude_rad = 2.0;
        }
        assert_eq!(through(&bad), None);
        let mut bad = example();
        if let Some(on) = &mut bad.on {
            on.cast[1].way[0].1 = f64::NAN;
        }
        assert_eq!(through(&bad), None);
    }
}
