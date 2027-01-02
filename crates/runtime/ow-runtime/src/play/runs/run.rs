//! One finished attempt at a challenge: its time, and what there was to see of
//! whoever made it.
//!
//! It holds places and looks and no controls, so that it can be shown on any build
//! and in any session, and never changes what it is shown in. What a [`Recording`]
//! holds is another thing: that brings back a whole world.
//!
//! [`Recording`]: crate::play::Recording

use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_scenario::Medal;
use ow_session::{Appearance, Dents, NetId, PlayerActivity, ReplicatedEntity, StandIn};
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first four bytes of a run that is kept.
const RUN_MAGIC: [u8; 4] = *b"OWRN";
/// The version of the format this build writes and reads.
const RUN_FORMAT_VERSION: u64 = 1;
/// Between two samples further apart than this, in metres, nobody went: they were put
/// there.
const PUT_THERE_M: f64 = 30.0;
/// The most figures one sample shows: a player, and what they sit on.
pub(super) const MOST_PARTS: usize = 4;
/// The most different looks a run has.
const MOST_LOOKS: usize = 250;

/// How somebody or something looked for a while.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Look {
    /// Who or what it was in the session the run was made in. People are dressed by it.
    pub(super) who: u64,
    pub(super) kind: StandIn,
    pub(super) size: Vec3,
    pub(super) color: [f32; 4],
    pub(super) ground_drop: f32,
}

/// Where one figure was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Part {
    /// Which of the run's looks it had.
    pub(super) look: u8,
    /// Where it was from where the run began, along the Earth-centred axes, in metres.
    pub(super) at_m: Vec3,
    pub(super) rotation: Quat,
}

/// What there was to see at one moment. The first of its parts is whom the camera
/// followed.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Sample {
    /// How long the attempt had taken, in seconds.
    pub(super) seconds: f32,
    pub(super) activity: PlayerActivity,
    pub(super) parts: Vec<Part>,
}

/// A finished attempt at a challenge.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// How long it took, in seconds.
    pub seconds: f64,
    /// The medal it earned.
    pub medal: Option<Medal>,
    /// How long it had taken as each step was done, in seconds. The first is 0.
    pub splits_s: Vec<f32>,
    /// Where it began, in Earth-centred metres.
    pub(super) origin: DVec3,
    pub(super) looks: Vec<Look>,
    pub(super) samples: Vec<Sample>,
}

/// What there is to see of a run at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct RunMoment {
    /// Whom the camera follows.
    pub own: NetId,
    /// Everybody and everything there is of it, in the order of their identifiers.
    pub entities: Vec<ReplicatedEntity>,
    /// What the player was doing.
    pub activity: PlayerActivity,
    /// How fast whom the camera follows went, in metres per second.
    pub speed_m_s: f64,
}

impl RunMoment {
    /// Whom the camera follows.
    pub fn followed(&self) -> Option<&ReplicatedEntity> {
        self.entities.iter().find(|entity| entity.id == self.own)
    }

    /// The same moment with somebody known by another identifier, such as the one the
    /// player has now: people are dressed by it.
    pub(super) fn with(mut self, was: NetId, is: NetId) -> Self {
        if self.entities.iter().any(|entity| entity.id == is) {
            return self;
        }
        for entity in self.entities.iter_mut().filter(|entity| entity.id == was) {
            entity.id = is;
        }
        self.entities.sort_by_key(|entity| entity.id);
        if self.own == was {
            self.own = is;
        }
        self
    }
}

/// The name a figure or an activity is kept by. Their codes on the wire may change with
/// a build, and these do not.
fn name_of(what: impl std::fmt::Debug) -> String {
    format!("{what:?}")
}

impl Run {
    /// Which of the run's looks this is, added if it is new. `None` when there are too many.
    pub(super) fn look(&mut self, look: Look) -> Option<u8> {
        let known = self.looks.iter().rposition(|held| *held == look);
        let place = known.unwrap_or_else(|| {
            self.looks.push(look);
            self.looks.len() - 1
        });
        if place >= MOST_LOOKS {
            self.looks.pop();
            return None;
        }
        u8::try_from(place).ok()
    }

    /// What there is to see of it so many seconds after it began: how it began before that,
    /// and how it ended after its end.
    pub fn at(&self, seconds: f64) -> Option<RunMoment> {
        let after = self
            .samples
            .partition_point(|sample| f64::from(sample.seconds) <= seconds);
        let from = self.samples.get(after.saturating_sub(1))?;
        let to = self.samples.get(after).unwrap_or(from);
        let apart_s = f64::from(to.seconds - from.seconds);
        let share = if apart_s > 0.0 {
            ((seconds - f64::from(from.seconds)) / apart_s).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let own = from.parts.first()?;
        let mut speed_m_s = 0.0;
        let mut entities = Vec::with_capacity(from.parts.len());
        for (place, part) in from.parts.iter().enumerate() {
            let look = self.looks.get(usize::from(part.look))?;
            let next = to
                .parts
                .iter()
                .find(|next| {
                    let next = self.looks.get(usize::from(next.look));
                    next.is_some_and(|next| next.who == look.who)
                })
                .filter(|next| f64::from(next.at_m.distance(part.at_m)) < PUT_THERE_M)
                .unwrap_or(part);
            if place == 0 && apart_s > 0.0 {
                speed_m_s = f64::from(next.at_m.distance(part.at_m)) / apart_s;
            }
            let at_m = part.at_m.lerp(next.at_m, share as f32);
            entities.push(ReplicatedEntity {
                id: NetId(look.who),
                transform: Transform::from_translation(self.origin + at_m.as_dvec3())
                    .with_rotation(part.rotation.slerp(next.rotation, share as f32)),
                appearance: Appearance::Figure {
                    kind: look.kind,
                    size: look.size,
                    color: look.color,
                    ground_drop: look.ground_drop,
                    dents: Dents::NONE,
                },
                guise: None,
            });
        }
        entities.sort_by_key(|entity| entity.id);
        entities.dedup_by_key(|entity| entity.id);
        Some(RunMoment {
            own: NetId(self.looks.get(usize::from(own.look))?.who),
            entities,
            activity: from.activity,
            speed_m_s,
        })
    }

    /// Who the player was in it, if they ever went on foot.
    pub(super) fn player(&self) -> Option<NetId> {
        let on_foot = |sample: &&Sample| sample.activity == PlayerActivity::OnFoot;
        let part = self.samples.iter().find(on_foot)?.parts.first()?;
        let look = self.looks.get(usize::from(part.look))?;
        Some(NetId(look.who))
    }

    /// The run as bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in RUN_MAGIC {
            w.u8(byte);
        }
        w.varint(RUN_FORMAT_VERSION);
        w.f64(self.seconds);
        w.string(self.medal.map_or("", Medal::word));
        w.varint(self.splits_s.len() as u64);
        for split in &self.splits_s {
            w.f32(*split);
        }
        for part in [self.origin.x, self.origin.y, self.origin.z] {
            w.f64(part);
        }
        w.varint(self.looks.len() as u64);
        for look in &self.looks {
            w.varint(look.who);
            w.string(&name_of(look.kind));
            for part in look.size.to_array().into_iter().chain(look.color) {
                w.f32(part);
            }
            w.f32(look.ground_drop);
        }
        let mut activities: Vec<PlayerActivity> = Vec::new();
        for sample in &self.samples {
            if !activities.contains(&sample.activity) {
                activities.push(sample.activity);
            }
        }
        w.varint(activities.len() as u64);
        for activity in &activities {
            w.string(&name_of(activity));
        }
        w.varint(self.samples.len() as u64);
        for sample in &self.samples {
            w.f32(sample.seconds);
            let activity = activities.iter().position(|held| *held == sample.activity);
            w.u8(activity.unwrap_or(0) as u8);
            w.u8(sample.parts.len().min(MOST_PARTS) as u8);
            for part in sample.parts.iter().take(MOST_PARTS) {
                w.u8(part.look);
                for along in part.at_m.to_array() {
                    w.f32(along);
                }
                let turned = part.rotation;
                for along in [turned.x, turned.y, turned.z, turned.w] {
                    let step = (along.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
                    w.u16(step as u16);
                }
            }
        }
        w.into_bytes()
    }

    /// Reads a run, rejecting anything malformed. A figure or an activity this build does not
    /// know is somebody on foot.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in RUN_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != RUN_FORMAT_VERSION {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let seconds = r.f64()?;
        let medal = Medal::from_word(r.string()?);
        let mut splits_s = Vec::new();
        for _ in 0..r.count(4)? {
            splits_s.push(r.f32()?);
        }
        let origin = DVec3::new(r.f64()?, r.f64()?, r.f64()?);
        let mut looks = Vec::new();
        for _ in 0..r.count(34)? {
            let who = r.varint()?;
            let kind = r.string()?;
            let kind = StandIn::ALL
                .iter()
                .copied()
                .find(|held| name_of(held) == kind);
            looks.push(Look {
                who,
                kind: kind.unwrap_or(StandIn::Person),
                size: Vec3::new(r.f32()?, r.f32()?, r.f32()?),
                color: [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
                ground_drop: r.f32()?,
            });
        }
        let mut activities = Vec::new();
        for _ in 0..r.count(1)? {
            let name = r.string()?;
            let known = PlayerActivity::ALL
                .iter()
                .copied()
                .find(|held| name_of(held) == name);
            activities.push(known.unwrap_or(PlayerActivity::OnFoot));
        }
        let mut samples: Vec<Sample> = Vec::new();
        for _ in 0..r.count(6)? {
            let at_s = r.f32()?;
            let code = r.u8()?;
            let activity = *activities
                .get(usize::from(code))
                .ok_or(WireError::UnknownTag(code))?;
            let mut parts = Vec::new();
            for _ in 0..r.u8()? {
                let look = r.u8()?;
                if usize::from(look) >= looks.len() {
                    return Err(WireError::UnknownTag(look));
                }
                let at_m = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
                let mut along = || -> Result<f32, WireError> {
                    Ok(f32::from(r.u16()? as i16) / f32::from(i16::MAX))
                };
                let turned = Quat::from_xyzw(along()?, along()?, along()?, along()?);
                parts.push(Part {
                    look,
                    at_m,
                    rotation: turned.normalize(),
                });
            }
            samples.push(Sample {
                seconds: at_s,
                activity,
                parts,
            });
        }
        let run = Self {
            seconds,
            medal,
            splits_s,
            origin,
            looks,
            samples,
        };
        if run.makes_sense() {
            Ok(run)
        } else {
            Err(WireError::WrongMagic)
        }
    }

    /// Whether every number is one, and time goes on.
    fn makes_sense(&self) -> bool {
        let numbers = self.seconds.is_finite()
            && self.seconds >= 0.0
            && self.origin.is_finite()
            && self.splits_s.iter().all(|split| split.is_finite())
            && self.looks.iter().all(|look| {
                look.size.is_finite()
                    && look.ground_drop.is_finite()
                    && look.color.iter().all(|part| part.is_finite())
            });
        let mut parts = self.samples.iter().flat_map(|sample| &sample.parts);
        numbers
            && parts.all(|part| part.at_m.is_finite())
            && self.samples.iter().all(|sample| sample.seconds.is_finite())
            && self
                .samples
                .windows(2)
                .all(|pair| pair[0].seconds <= pair[1].seconds)
    }
}

#[cfg(test)]
pub(super) fn sample_run(seconds: f64) -> Run {
    let person = Look {
        who: 7,
        kind: StandIn::Person,
        size: Vec3::new(0.5, 1.8, 0.3),
        color: [0.2, 0.4, 0.8, 1.0],
        ground_drop: 0.0,
    };
    let bike = Look {
        who: 3,
        kind: StandIn::Bike,
        size: Vec3::new(0.6, 1.1, 1.8),
        ..person
    };
    let rider = Look {
        kind: StandIn::Riding,
        ..person
    };
    let part = |look, east_m: f32| Part {
        look,
        at_m: Vec3::new(east_m, 0.0, 0.0),
        rotation: Quat::IDENTITY,
    };
    Run {
        seconds,
        medal: Some(Medal::Silver),
        splits_s: vec![0.0, 1.0, seconds as f32],
        origin: DVec3::new(-2.5e6, -4.6e6, 3.5e6),
        looks: vec![person, bike, rider],
        samples: vec![
            Sample {
                seconds: 0.0,
                activity: PlayerActivity::OnFoot,
                parts: vec![part(0, 0.0)],
            },
            Sample {
                seconds: 1.0,
                activity: PlayerActivity::Riding,
                parts: vec![part(1, 2.0), part(2, 2.0)],
            },
            Sample {
                seconds: seconds as f32,
                activity: PlayerActivity::Riding,
                parts: vec![part(1, 22.0), part(2, 22.0)],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_survives_the_trip_through_bytes() {
        let run = sample_run(6.0);
        assert_eq!(Run::decode(&run.encode()).unwrap(), run);
    }

    #[test]
    fn rubbish_is_refused() {
        assert_eq!(Run::decode(b"JUNK"), Err(WireError::WrongMagic));
        let bytes = sample_run(6.0).encode();
        for cut in 0..bytes.len() {
            assert!(Run::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut backwards = sample_run(6.0);
        backwards.samples.swap(0, 2);
        assert!(Run::decode(&backwards.encode()).is_err());
        let mut nowhere = sample_run(6.0);
        nowhere.origin.x = f64::NAN;
        assert!(Run::decode(&nowhere.encode()).is_err());
    }

    #[test]
    fn it_is_shown_between_its_samples_and_stands_at_its_ends() {
        let run = sample_run(6.0);
        let east_m = |seconds: f64| {
            let moment = run.at(seconds).unwrap();
            moment.followed().unwrap().transform.translation.x - run.origin.x
        };
        assert_eq!(east_m(-1.0), 0.0);
        assert!((east_m(3.5) - 12.0).abs() < 1e-3);
        assert_eq!(east_m(99.0), 22.0);
        // Somebody on foot goes to where they next sit.
        assert!((east_m(0.5) - 1.0).abs() < 1e-3);
        let moment = run.at(3.5).unwrap();
        assert_eq!(moment.own, NetId(3));
        assert_eq!(moment.entities.len(), 2);
        assert_eq!(moment.activity, PlayerActivity::Riding);
        assert!((moment.speed_m_s - 4.0).abs() < 1e-3);
    }

    #[test]
    fn nobody_glides_over_to_where_they_were_put() {
        let mut run = sample_run(6.0);
        for part in &mut run.samples[2].parts {
            part.at_m.x = 500.0;
        }
        let moment = run.at(5.9).unwrap();
        let at = moment.followed().unwrap().transform.translation;
        assert_eq!(at.x - run.origin.x, 2.0);
        assert_eq!(moment.speed_m_s, 0.0);
    }
}
