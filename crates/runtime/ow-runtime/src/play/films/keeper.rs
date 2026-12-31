//! Noting down what there is to see as the game is played, so that the last of it can be kept
//! once something has happened that was worth it.

use super::take::{Look, Note, Scene, Take, Track};
use ow_math::{DVec3, Transform, Vec3};
use ow_session::{Appearance, NetId, PlayerActivity, ReplicatedEntity};
use ow_sound::Noise;
use ow_weather::Weather;
use std::collections::{BTreeMap, VecDeque};

/// How much of it is kept, in seconds.
pub(crate) const KEPT_S: f64 = 60.0;
/// How often things are noted down, in seconds.
const EVERY_S: f64 = 0.05;
/// How often the hour and the weather are.
const SCENE_EVERY_S: f64 = 1.0;
/// A note is left out that is no further than this from where the notes beside it have the
/// thing, in metres, and turned no further from it, in radians.
const NEAR_M: f32 = 0.012;
const NEAR_RAD: f32 = 0.012;
/// Two notes of a thing that moves are never further apart than this, in seconds.
const GAP_S: f64 = 0.6;
/// Farther from where notes began than this, in metres, they begin anew: numbers would get
/// coarse, and a film of somewhere else is another film.
const FROM_ORIGIN_M: f64 = 6_000.0;
/// How much more than is kept is held before the oldest is let go, in seconds.
const LET_GO_EVERY_S: f64 = 2.0;
/// The shortest that is worth keeping, in seconds.
const SHORTEST_S: f64 = 1.0;
/// The most noises that are held at once.
const MOST_NOISES_HELD: usize = 6_000;

/// What a player sees at a moment, beside everybody and everything.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Standing {
    /// Whom their camera follows.
    pub(crate) own: NetId,
    pub(crate) activity: PlayerActivity,
    /// The moment in the world, in seconds since 1970.
    pub(crate) world_s: f64,
    /// The time the waves are drawn at, in seconds.
    pub(crate) sea_s: f64,
    pub(crate) weather: Weather,
}

/// Somebody or something being noted down.
#[derive(Debug, Clone)]
struct Followed {
    looks: VecDeque<Look>,
    notes: VecDeque<Note>,
    /// Where it was when it was last seen, if that is not among the notes.
    last: Option<Note>,
}

/// The last minute of play.
#[derive(Debug, Clone, Default)]
pub(crate) struct Keeper {
    /// How long it has been at it, in seconds.
    now_s: f64,
    since_note_s: f64,
    origin: Option<DVec3>,
    began_s: f64,
    let_go_s: f64,
    scenes: VecDeque<Scene>,
    things: BTreeMap<u64, Followed>,
    /// What the server said was heard, and when.
    noises: VecDeque<(f64, Noise)>,
}

/// Whether a thing went in a straight line and evenly from `a` over `b` to `c`.
fn is_between(a: &Note, b: &Note, c: &Note) -> bool {
    let share = ((b.at_s - a.at_s) / (c.at_s - a.at_s).max(1e-6)) as f32;
    a.at_m.lerp(c.at_m, share).distance(b.at_m) < NEAR_M
        && a.rotation
            .slerp(c.rotation, share)
            .angle_between(b.rotation)
            < NEAR_RAD
}

fn is_still(a: &Note, b: &Note) -> bool {
    a.at_m.distance(b.at_m) < NEAR_M && a.rotation.angle_between(b.rotation) < NEAR_RAD
}

impl Followed {
    fn new(note: Note, look: Look) -> Self {
        Self {
            looks: VecDeque::from([look]),
            notes: VecDeque::from([note]),
            last: None,
        }
    }

    /// Notes where it is. What is left out is what the notes on both sides say as well.
    fn note(&mut self, note: Note) {
        let Some(before) = self.notes.back().copied() else {
            self.notes.push_back(note);
            return;
        };
        if before.is_gone {
            self.notes.push_back(note);
            self.last = None;
            return;
        }
        let Some(last) = self.last else {
            self.last = Some(note);
            return;
        };
        let rests = is_still(&before, &last) && is_still(&before, &note);
        let goes_on = is_between(&before, &last, &note) && note.at_s - before.at_s < GAP_S;
        if !rests && !goes_on {
            self.notes.push_back(last);
        }
        self.last = Some(note);
    }

    /// Notes that it is not to be seen any more.
    fn go(&mut self, at_s: f64) {
        self.notes.extend(self.last.take());
        if let Some(before) = self.notes.back().copied().filter(|note| !note.is_gone) {
            let gone = Note {
                at_s,
                is_gone: true,
                ..before
            };
            self.notes.push_back(gone);
        }
    }

    fn is_gone(&self) -> bool {
        self.last.is_none() && self.notes.back().is_none_or(|note| note.is_gone)
    }

    /// Lets go of what was over before a time. Returns whether anything is left.
    fn forget(&mut self, before_s: f64) -> bool {
        while self.notes.get(1).is_some_and(|next| next.at_s <= before_s) {
            self.notes.pop_front();
        }
        while (self.looks.get(1)).is_some_and(|next| next.from_s <= before_s) {
            self.looks.pop_front();
        }
        !(self.notes.len() == 1 && self.is_gone())
    }

    /// The same from a time on, which becomes the beginning.
    fn since(&self, who: u64, from_s: f64) -> Track {
        let notes = self.notes.iter().chain(&self.last);
        Track {
            who,
            looks: (self.looks.iter())
                .map(|look| Look {
                    from_s: (look.from_s - from_s).max(0.0),
                    ..look.clone()
                })
                .collect(),
            notes: notes
                .map(|note| Note {
                    at_s: note.at_s - from_s,
                    ..*note
                })
                .collect(),
        }
    }
}

impl Keeper {
    /// Lets go of everything, as when the player is put somewhere else.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// How much there is to keep, in seconds.
    pub(crate) fn seconds(&self) -> f64 {
        (self.now_s - self.began_s).clamp(0.0, KEPT_S)
    }

    /// Notes what the server says was heard since the frame before. It is to be called before
    /// what there is to see in the frame is noted.
    pub(crate) fn hear(&mut self, elapsed_s: f64, noises: &[Noise]) {
        let at_s = self.now_s
            + if elapsed_s.is_finite() {
                elapsed_s.max(0.0)
            } else {
                0.0
            };
        self.noises
            .extend(noises.iter().map(|noise| (at_s, *noise)));
        let too_many = self.noises.len().saturating_sub(MOST_NOISES_HELD);
        self.noises.drain(..too_many);
    }

    /// Notes what there is to see, `elapsed_s` seconds after it was last called.
    pub(crate) fn note(
        &mut self,
        elapsed_s: f64,
        standing: &Standing,
        entities: &[ReplicatedEntity],
    ) {
        if elapsed_s.is_finite() {
            self.now_s += elapsed_s.max(0.0);
            self.since_note_s += elapsed_s.max(0.0);
        }
        if self.since_note_s < EVERY_S && self.origin.is_some() {
            return;
        }
        let Some(own) = entities.iter().find(|entity| entity.id == standing.own) else {
            return;
        };
        let here = own.transform.translation;
        if (self.origin).is_some_and(|origin| origin.distance(here) > FROM_ORIGIN_M) {
            self.clear();
        }
        let origin = *self.origin.get_or_insert(here);
        self.since_note_s = 0.0;
        let now_s = self.now_s;
        let is_news = self.scenes.back().is_none_or(|scene| {
            now_s - scene.from_s >= SCENE_EVERY_S
                || scene.own != standing.own.0
                || scene.activity != standing.activity
        });
        if is_news {
            self.scenes.push_back(Scene {
                from_s: now_s,
                own: standing.own.0,
                activity: standing.activity,
                world_s: standing.world_s,
                sea_s: standing.sea_s,
                weather: standing.weather,
            });
        }
        // Both are in the order of their identifiers, but nothing here depends on it.
        let mut seen = std::collections::BTreeSet::new();
        for entity in entities {
            if entity.appearance == Appearance::Hidden {
                continue;
            }
            seen.insert(entity.id.0);
            self.follow(entity, origin);
        }
        for (who, thing) in &mut self.things {
            if !seen.contains(who) && !thing.is_gone() {
                thing.go(now_s);
            }
        }
        if now_s - self.let_go_s > LET_GO_EVERY_S {
            self.let_go_s = now_s;
            let before_s = now_s - KEPT_S;
            self.began_s = self.began_s.max(before_s);
            self.things.retain(|_, thing| thing.forget(before_s));
            while (self.noises.front()).is_some_and(|(at_s, _)| *at_s <= before_s) {
                self.noises.pop_front();
            }
            while (self.scenes.get(1)).is_some_and(|next| next.from_s <= before_s) {
                self.scenes.pop_front();
            }
        }
    }

    fn follow(&mut self, entity: &ReplicatedEntity, origin: DVec3) {
        let Transform {
            translation,
            rotation,
            scale,
        } = entity.transform;
        let note = Note {
            at_s: self.now_s,
            at_m: (translation - origin).as_vec3(),
            rotation,
            is_gone: false,
        };
        let look = |scale: Vec3| Look {
            from_s: note.at_s,
            look: entity.appearance.clone(),
            guise: entity.guise,
            scale,
        };
        let Some(thing) = self.things.get_mut(&entity.id.0) else {
            (self.things).insert(entity.id.0, Followed::new(note, look(scale)));
            return;
        };
        thing.note(note);
        let is_same = thing.looks.back().is_some_and(|held| {
            held.look == entity.appearance && held.guise == entity.guise && held.scale == scale
        });
        if !is_same {
            thing.looks.push_back(look(scale));
        }
    }

    /// The last of it, as much as there is up to a minute.
    pub(crate) fn keep(&self) -> Option<Take> {
        let origin = self.origin?;
        let from_s = self.now_s - self.seconds();
        let seconds = self.now_s - from_s;
        if seconds < SHORTEST_S {
            return None;
        }
        // How things stood at the beginning is how they were last said to before it.
        let first = (self.scenes).partition_point(|scene| scene.from_s <= from_s);
        let scenes = self.scenes.iter().skip(first.saturating_sub(1));
        let scenes: Vec<Scene> = scenes
            .map(|scene| {
                let late_s = (from_s - scene.from_s).max(0.0);
                Scene {
                    from_s: scene.from_s + late_s - from_s,
                    world_s: scene.world_s + late_s,
                    sea_s: scene.sea_s + late_s,
                    ..*scene
                }
            })
            .collect();
        let tracks = self.things.iter().filter_map(|(who, thing)| {
            let mut thing = thing.clone();
            let mut track = thing.forget(from_s).then(|| thing.since(*who, from_s))?;
            // One that began before is cut where the take begins.
            let cut = (track.notes.first()?.at_s < 0.0)
                .then(|| track.at(0.0, DVec3::ZERO))
                .flatten();
            if let (Some(at), Some(first)) = (cut, track.notes.first_mut()) {
                first.at_s = 0.0;
                first.at_m = at.transform.translation.as_vec3();
                first.rotation = at.transform.rotation;
            }
            for note in &mut track.notes {
                note.at_s = note.at_s.max(0.0);
            }
            Some(track)
        });
        Some(Take {
            seconds,
            origin,
            tracks: tracks.collect(),
            scenes,
            noises: (self.noises.iter())
                .filter(|(at_s, _)| *at_s >= from_s)
                .map(|(at_s, noise)| (at_s - from_s, *noise))
                .collect(),
        })
    }
}
