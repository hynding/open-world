//! What there was to see round the player for a minute or so: everybody and everything the
//! server showed them, the hour and the weather.
//!
//! It holds places and looks and no controls, like a [`Run`](crate::play::Run), so it can be
//! shown on any build and in any session. Unlike a run it has everyone in it.

use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_session::{
    Appearance, Guise, NetId, PlayerActivity, ReplicatedEntity, read_horizon, read_look,
    read_weather, write_horizon, write_look, write_weather,
};
use ow_sound::{MOST_NOISES, Noise, Noises};
use ow_weather::Weather;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first four bytes of a moment that is kept.
const TAKE_MAGIC: [u8; 4] = *b"OWMO";
/// The version of the format this build writes, and the oldest it reads: in the first nothing
/// was said of what was heard, and the rain all round is told since the third.
const TAKE_FORMAT_VERSION: u64 = 3;
const OLDEST_VERSION: u64 = 1;
const HORIZON_SINCE_VERSION: u64 = 3;
/// How finely places are written, in steps to a metre, and times, in steps to a second.
const STEPS_PER_M: f32 = 200.0;
const STEPS_PER_S: f64 = 100.0;
/// Between two notes further apart than this, in metres, nobody went: they were put there.
const PUT_THERE_M: f32 = 30.0;
/// The most a moment holds of anything, so that rubbish takes no memory.
const MOST: usize = 2_000_000;

/// Where something was at one time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Note {
    /// In seconds.
    pub(super) at_s: f64,
    /// From where the moment is, along the Earth-centred axes, in metres.
    pub(super) at_m: Vec3,
    pub(super) rotation: Quat,
    /// Whether it was not to be seen from then on.
    pub(super) is_gone: bool,
}

/// How something looked from a time on.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Look {
    pub(super) from_s: f64,
    pub(super) look: Appearance,
    pub(super) guise: Option<Guise>,
    pub(super) scale: Vec3,
}

/// Somebody or something, for as long as it was seen.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Track {
    pub(super) who: u64,
    /// In the order of their times; never empty.
    pub(super) looks: Vec<Look>,
    /// The same.
    pub(super) notes: Vec<Note>,
}

/// How things stood from a time on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scene {
    pub(super) from_s: f64,
    /// Whom the player's camera followed.
    pub(super) own: u64,
    pub(super) activity: PlayerActivity,
    /// The moment in the world, in seconds since 1970.
    pub(super) world_s: f64,
    /// The time the waves were drawn at, in seconds.
    pub(super) sea_s: f64,
    pub(super) weather: Weather,
}

/// A minute or so of play, to be shown again.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Take {
    /// How long it is, in seconds.
    pub(crate) seconds: f64,
    /// Where it is, in Earth-centred metres.
    pub(super) origin: DVec3,
    pub(super) scenes: Vec<Scene>,
    pub(super) tracks: Vec<Track>,
    /// What the server said was heard, and when, in seconds, in the order of their times.
    pub(super) noises: Vec<(f64, Noise)>,
}

/// What there is to see of a moment at one time.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Seen {
    /// Whom the player's camera followed.
    pub(crate) own: NetId,
    pub(crate) activity: PlayerActivity,
    /// The moment in the world, in seconds since 1970.
    pub(crate) world_s: f64,
    /// The time the waves were drawn at, in seconds.
    pub(crate) sea_s: f64,
    pub(crate) weather: Weather,
    /// Everybody and everything, in the order of their identifiers.
    pub(crate) entities: Vec<ReplicatedEntity>,
}

impl Seen {
    /// Whom the player's camera followed.
    pub(crate) fn followed(&self) -> Option<&ReplicatedEntity> {
        self.entities.iter().find(|entity| entity.id == self.own)
    }
}

/// The last of some things in the order of their times that is there at a time, or the first.
fn last_at<T>(things: &[T], from_s: impl Fn(&T) -> f64, at_s: f64) -> Option<&T> {
    let after = things.partition_point(|thing| from_s(thing) <= at_s);
    things.get(after.saturating_sub(1))
}

impl Track {
    pub(super) fn at(&self, at_s: f64, origin: DVec3) -> Option<ReplicatedEntity> {
        let after = self.notes.partition_point(|note| note.at_s <= at_s);
        // Before the first it had not come yet.
        let from = self.notes.get(after.checked_sub(1)?)?;
        if from.is_gone {
            return None;
        }
        let to = self
            .notes
            .get(after)
            .filter(|to| !to.is_gone && to.at_m.distance(from.at_m) < PUT_THERE_M)
            .unwrap_or(from);
        let apart_s = to.at_s - from.at_s;
        let share = if apart_s > 0.0 {
            ((at_s - from.at_s) / apart_s).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let look = last_at(&self.looks, |look| look.from_s, at_s)?;
        Some(ReplicatedEntity {
            id: NetId(self.who),
            transform: Transform {
                translation: origin + from.at_m.lerp(to.at_m, share).as_dvec3(),
                rotation: from.rotation.slerp(to.rotation, share),
                scale: look.scale,
            },
            appearance: look.look.clone(),
            guise: look.guise,
        })
    }
}

impl Take {
    /// What there is to see so many seconds after its beginning.
    pub(crate) fn at(&self, seconds: f64) -> Option<Seen> {
        let at_s = seconds.clamp(0.0, self.seconds);
        let scene = last_at(&self.scenes, |scene| scene.from_s, at_s)?;
        let tracks = self.tracks.iter();
        Some(Seen {
            own: NetId(scene.own),
            activity: scene.activity,
            world_s: scene.world_s + (at_s - scene.from_s),
            sea_s: scene.sea_s + (at_s - scene.from_s),
            weather: scene.weather,
            entities: tracks.filter_map(|it| it.at(at_s, self.origin)).collect(),
        })
    }

    /// What was heard after `from_s` and up to `to_s`, in seconds after its beginning.
    pub(crate) fn noises(&self, from_s: f64, to_s: f64) -> impl Iterator<Item = Noise> + '_ {
        let first = self.noises.partition_point(|(at_s, _)| *at_s <= from_s);
        let noises = self.noises.iter().skip(first);
        noises
            .take_while(move |(at_s, _)| *at_s <= to_s)
            .map(|(_, noise)| *noise)
    }

    /// The moment as bytes.
    pub(crate) fn encode(&self) -> Vec<u8> {
        self.encode_as(TAKE_FORMAT_VERSION)
    }

    /// The moment as the build that wrote a version of the format did, without what that did
    /// not know of yet.
    pub(super) fn encode_as(&self, version: u64) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in TAKE_MAGIC {
            w.u8(byte);
        }
        w.varint(version);
        let steps = |seconds: f64| (seconds.max(0.0) * STEPS_PER_S).round() as u64;
        w.varint(steps(self.seconds));
        for part in [self.origin.x, self.origin.y, self.origin.z] {
            w.f64(part);
        }
        w.varint(self.scenes.len() as u64);
        for scene in &self.scenes {
            w.varint(steps(scene.from_s));
            w.varint(scene.own);
            w.string(&format!("{:?}", scene.activity));
            w.f64(scene.world_s);
            w.f64(scene.sea_s);
            write_weather(&mut w, &scene.weather);
            if version >= HORIZON_SINCE_VERSION {
                write_horizon(&mut w, &scene.weather.horizon);
            }
        }
        w.varint(self.tracks.len() as u64);
        for track in &self.tracks {
            w.varint(track.who);
            w.varint(track.looks.len() as u64);
            for look in &track.looks {
                w.varint(steps(look.from_s));
                write_look(&mut w, &look.look, look.guise);
                for part in look.scale.to_array() {
                    w.short_f32(part);
                }
            }
            w.varint(track.notes.len() as u64);
            let (mut last, mut last_m) = (0, [0_i64; 3]);
            for note in &track.notes {
                let at = steps(note.at_s);
                // One bit says whether it is gone, for which no place is needed.
                w.varint((at - last) << 1 | u64::from(note.is_gone));
                last = at;
                if note.is_gone {
                    continue;
                }
                for (along, last) in note.at_m.to_array().into_iter().zip(&mut last_m) {
                    let along = f64::from(along * STEPS_PER_M).round() as i64;
                    w.signed_varint(along - *last);
                    *last = along;
                }
                w.u32(turned_small(note.rotation));
            }
        }
        if version == OLDEST_VERSION {
            return w.into_bytes();
        }
        // Those heard at one time are written together, as they are sent.
        let together: Vec<&[(f64, Noise)]> = self
            .noises
            .chunk_by(|a, b| steps(a.0) == steps(b.0))
            .flat_map(|alike| alike.chunks(MOST_NOISES))
            .collect();
        w.varint(together.len() as u64);
        for noises in together {
            w.varint(noises.first().map_or(0, |(at_s, _)| steps(*at_s)));
            let noises = noises.iter().map(|(_, noise)| *noise).collect();
            w.bytes(&Noises { noises }.encode());
        }
        w.into_bytes()
    }

    /// Reads a moment, rejecting anything malformed.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in TAKE_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if !(OLDEST_VERSION..=TAKE_FORMAT_VERSION).contains(&version) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let seconds = |steps: u64| steps as f64 / STEPS_PER_S;
        let long_s = seconds(r.varint()?);
        let origin = DVec3::new(r.f64()?, r.f64()?, r.f64()?);
        let mut scenes = Vec::new();
        for _ in 0..r.count(60)? {
            let (from_s, own) = (seconds(r.varint()?), r.varint()?);
            let name = r.string()?;
            let activity = PlayerActivity::ALL
                .iter()
                .copied()
                .find(|held| format!("{held:?}") == name);
            scenes.push(Scene {
                from_s,
                own,
                activity: activity.unwrap_or(PlayerActivity::OnFoot),
                world_s: r.f64()?,
                sea_s: r.f64()?,
                weather: {
                    let mut weather = read_weather(&mut r)?;
                    if version >= HORIZON_SINCE_VERSION {
                        weather.horizon = read_horizon(&mut r)?;
                    }
                    weather
                },
            });
        }
        let mut tracks: Vec<Track> = Vec::new();
        for _ in 0..r.count(8)? {
            let who = r.varint()?;
            let mut looks = Vec::new();
            for _ in 0..r.count(9)? {
                let from_s = seconds(r.varint()?);
                let (look, guise) = read_look(&mut r)?;
                let scale = Vec3::new(r.short_f32()?, r.short_f32()?, r.short_f32()?);
                looks.push(Look {
                    from_s,
                    look,
                    guise,
                    scale,
                });
            }
            let mut notes = Vec::new();
            let (mut last, mut last_m) = (0_u64, [0_i64; 3]);
            let mut held = Quat::IDENTITY;
            for _ in 0..r.count(1)?.min(MOST) {
                let word = r.varint()?;
                last = last.saturating_add(word >> 1);
                let is_gone = word & 1 == 1;
                if !is_gone {
                    for along in &mut last_m {
                        *along = along.saturating_add(r.signed_varint()?);
                    }
                    held = turned_back(r.u32()?);
                }
                notes.push(Note {
                    at_s: seconds(last),
                    at_m: Vec3::from_array(last_m.map(|along| along as f32 / STEPS_PER_M)),
                    rotation: held,
                    is_gone,
                });
            }
            tracks.push(Track { who, looks, notes });
        }
        let mut noises = Vec::new();
        if version > OLDEST_VERSION {
            for _ in 0..r.count(2)? {
                let at_s = seconds(r.varint()?);
                let heard = Noises::decode(r.bytes()?)?.noises;
                noises.extend(heard.into_iter().map(|noise| (at_s, noise)));
            }
        }
        let take = Self {
            seconds: long_s,
            origin,
            scenes,
            tracks,
            noises,
        };
        if take.makes_sense() {
            Ok(take)
        } else {
            Err(WireError::WrongMagic)
        }
    }

    /// Whether every number is one, there is something to see and time goes on.
    fn makes_sense(&self) -> bool {
        self.origin.is_finite()
            && !self.scenes.is_empty()
            && (self.scenes.iter()).all(|scene| (scene.world_s + scene.sea_s).is_finite())
            && (self.noises.windows(2)).all(|pair| pair[0].0 <= pair[1].0)
            && (self.scenes.windows(2)).all(|pair| pair[0].from_s <= pair[1].from_s)
            && (self.tracks.windows(2)).all(|pair| pair[0].who < pair[1].who)
            && self.tracks.iter().all(|track| {
                !track.looks.is_empty()
                    && (track.looks.windows(2)).all(|pair| pair[0].from_s <= pair[1].from_s)
                    && track.looks.iter().all(|look| look.scale.is_finite())
            })
    }
}

/// The largest any part but the largest of a turn can be, and the steps it is written in.
const LARGEST_OTHER: f32 = std::f32::consts::FRAC_1_SQRT_2;
const TURN_STEPS: f32 = 1_023.0;

/// A turn in 32 bits: which of its four parts is the largest, and the other three.
fn turned_small(turn: Quat) -> u32 {
    let parts = [turn.x, turn.y, turn.z, turn.w];
    let largest = (0..4)
        .max_by(|a, b| parts[*a].abs().total_cmp(&parts[*b].abs()))
        .unwrap_or(3);
    let sign = if parts[largest] < 0.0 { -1.0 } else { 1.0 };
    let others = (0..4).filter(|place| *place != largest);
    others.fold(largest as u32, |word, place| {
        let share = (parts[place] * sign / LARGEST_OTHER * 0.5 + 0.5).clamp(0.0, 1.0);
        word << 10 | (share * TURN_STEPS).round() as u32
    })
}

/// The turn [`turned_small`] wrote.
fn turned_back(word: u32) -> Quat {
    let largest = (word >> 30) as usize;
    let mut parts = [0.0_f32; 4];
    let others = (0..4).filter(|place| *place != largest);
    for (nth, place) in others.enumerate() {
        let step = word >> (20 - 10 * nth) & 1_023;
        parts[place] = (step as f32 / TURN_STEPS - 0.5) * 2.0 * LARGEST_OTHER;
    }
    let rest: f32 = parts.iter().map(|part| part * part).sum();
    parts[largest] = (1.0 - rest).max(0.0).sqrt();
    Quat::from_xyzw(parts[0], parts[1], parts[2], parts[3]).normalize()
}
