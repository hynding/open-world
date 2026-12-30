//! Noting down what there is to see of a player while they attempt a challenge.

use super::run::{Look, MOST_PARTS, Part, Run, Sample};
use crate::seats::sits_on;
use ow_math::Transform;
use ow_session::{Appearance, Finish, NetId, PlayerActivity, ReplicatedEntity};

/// How often it is noted down at first, in seconds.
const EVERY_S: f32 = 0.1;
/// The most samples a run holds. When there are as many every other one goes, and from
/// then on they are taken half as often: a long run takes no more room than a short one.
const MOST_SAMPLES: usize = 3_000;

/// An attempt being noted down.
#[derive(Debug, Clone)]
pub(super) struct Recorder {
    run: Run,
    every_s: f32,
}

/// What an entity looks like, if it is a figure.
fn look_of(entity: &ReplicatedEntity) -> Option<Look> {
    match entity.appearance {
        Appearance::Figure {
            kind,
            size,
            color,
            ground_drop,
            ..
        } => Some(Look {
            who: entity.id.0,
            kind,
            size: size.mul_elements(entity.transform.scale),
            color,
            ground_drop,
        }),
        _ => None,
    }
}

impl Recorder {
    /// Begins to note down an attempt of whoever is followed.
    pub(super) fn new(followed: &Transform) -> Self {
        Self {
            run: Run {
                seconds: 0.0,
                medal: None,
                splits_s: vec![0.0],
                origin: followed.translation,
                looks: Vec::new(),
                samples: Vec::new(),
            },
            every_s: EVERY_S,
        }
    }

    /// Notes where the player is `seconds` into the attempt, if it is time to again or
    /// `anyway`.
    pub(super) fn note(
        &mut self,
        seconds: f32,
        activity: PlayerActivity,
        own: NetId,
        entities: &[ReplicatedEntity],
        anyway: bool,
    ) {
        let last = self.run.samples.last();
        let since_s = last.map_or(f32::INFINITY, |last| seconds - last.seconds);
        if since_s <= 0.0 || (since_s < self.every_s && !anyway) {
            return;
        }
        let Some(followed) = entities.iter().find(|entity| entity.id == own) else {
            return;
        };
        let Some(ridden) = look_of(followed) else {
            return;
        };
        let aboard = entities.iter().filter(|entity| {
            let (at, on) = (&entity.transform, &followed.transform);
            entity.id != own && sits_on(at, on, ridden.kind, ridden.size, ridden.ground_drop)
        });
        let mut parts = Vec::new();
        for entity in std::iter::once(followed).chain(aboard).take(MOST_PARTS) {
            let look = look_of(entity).and_then(|look| self.run.look(look));
            let Some(look) = look else {
                continue;
            };
            parts.push(Part {
                look,
                at_m: (entity.transform.translation - self.run.origin).as_vec3(),
                rotation: entity.transform.rotation,
            });
        }
        // Without whom the camera follows there is nothing to show.
        if parts
            .first()
            .is_none_or(|part| self.run.looks[usize::from(part.look)].who != own.0)
        {
            return;
        }
        if self.run.samples.len() >= MOST_SAMPLES {
            let mut place = 0;
            self.run.samples.retain(|_| {
                place += 1;
                place % 2 == 1
            });
            self.every_s *= 2.0;
        }
        self.run.samples.push(Sample {
            seconds,
            activity,
            parts,
        });
    }

    /// Notes that steps are done, `seconds` into the attempt, up to `done` of them.
    pub(super) fn split(&mut self, done: usize, seconds: f32) {
        while self.run.splits_s.len() < done {
            self.run.splits_s.push(seconds);
        }
    }

    /// The run, finished.
    pub(super) fn finish(mut self, finish: Finish) -> Run {
        self.run.seconds = f64::from(finish.seconds);
        self.run.medal = finish.medal;
        self.run
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seats::{aboard, seat};
    use ow_math::{DVec3, Vec3};
    use ow_session::{Dents, StandIn};

    fn figure(id: u64, kind: StandIn, size: Vec3, at: Transform) -> ReplicatedEntity {
        ReplicatedEntity {
            id: NetId(id),
            transform: at,
            appearance: Appearance::Figure {
                kind,
                size,
                color: [1.0; 4],
                ground_drop: 0.0,
                dents: Dents::NONE,
            },
            guise: None,
        }
    }

    #[test]
    fn a_rider_is_noted_with_their_bicycle_and_nobody_else_is() {
        let size = Vec3::new(0.6, 1.1, 1.8);
        let at = Transform::from_translation(DVec3::new(5.0e6, 2.0, -3.0e6));
        let on = seat(StandIn::Bike, size, 0.0, 0, 0.0).unwrap();
        let tall = Vec3::new(0.5, 1.8, 0.3);
        let aside = Transform::from_translation(at.translation + DVec3::new(3.0, 0.0, 0.0));
        let entities = [
            figure(4, StandIn::Bike, size, at),
            figure(5, StandIn::Riding, tall, aboard(&at, &on)),
            figure(6, StandIn::Person, tall, aside),
        ];
        let mut recorder = Recorder::new(&at);
        for tick in 0..60 {
            let seconds = tick as f32 / 60.0;
            recorder.note(
                seconds,
                PlayerActivity::Riding,
                NetId(4),
                &entities,
                tick == 59,
            );
        }
        recorder.split(2, 0.5);
        let run = recorder.finish(Finish {
            seconds: 0.99,
            medal: None,
        });
        assert!(
            (9..=12).contains(&run.samples.len()),
            "{}",
            run.samples.len()
        );
        assert_eq!(run.samples.last().unwrap().seconds, 59.0 / 60.0);
        assert_eq!(run.splits_s, [0.0, 0.5]);
        let ids: Vec<u64> = run
            .at(0.4)
            .unwrap()
            .entities
            .iter()
            .map(|e| e.id.0)
            .collect();
        assert_eq!(ids, [4, 5]);
    }

    #[test]
    fn a_long_run_takes_no_more_room_than_a_short_one() {
        let at = Transform::from_translation(DVec3::new(5.0e6, 2.0, -3.0e6));
        let walker = [figure(1, StandIn::Person, Vec3::new(0.5, 1.8, 0.3), at)];
        let mut recorder = Recorder::new(&at);
        for tick in 0..36_000 {
            let seconds = tick as f32 * 0.1;
            recorder.note(seconds, PlayerActivity::OnFoot, NetId(1), &walker, false);
        }
        let run = recorder.finish(Finish {
            seconds: 3_600.0,
            medal: None,
        });
        assert!(run.samples.len() <= MOST_SAMPLES);
        assert_eq!(run.samples[0].seconds, 0.0);
        assert!(run.samples.last().unwrap().seconds > 3_590.0);
        assert!(run.encode().len() < 120_000, "{}", run.encode().len());
    }
}
