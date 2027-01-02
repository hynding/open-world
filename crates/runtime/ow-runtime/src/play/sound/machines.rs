//! Working machines: the engine of a digger, the motors of forklifts and cranes, and the winch
//! and the rams as they lift.

use super::mixer::{Mixer, Sounding};
use super::others::{diesel, motor};
use super::scene::SoundScene;
use crate::machine_mesh::machine_of;
use ow_math::DVec3;
use ow_session::NetId;
use ow_sound::Recipe;
use ow_vehicles::{JOINTS, MachineKind, hangs_from};
use std::collections::BTreeMap;

/// How far off they are heard, in metres.
const WITHIN_M: f64 = 180.0;
/// How soon what is heard follows what is seen, in seconds.
const STEADIES_S: f64 = 0.12;
/// How long an engine runs on once its machine stands still, in seconds.
const RUNS_ON_S: f64 = 20.0;
/// A joint that goes slower than this is at rest, and one this fast is at its fastest, in
/// metres or radians per second.
const JOINT_M_S: (f32, f32) = (0.02, 0.9);
/// How fast the engine of a digger turns at rest and how much faster at work, in turns a minute.
const DIGGER_RPM: (f32, f32) = (950.0, 1_000.0);
/// How much quieter the small motors and the rams are than what was recorded, in decibels.
const SMALL_DB: f32 = -6.0;
const RAMS_DB: f32 = -9.0;
/// The same for the winch of a crane over a building, which is large.
const LARGE_DB: f32 = 4.0;

#[derive(Debug, Clone, Copy)]
struct Heard {
    at: DVec3,
    joints: [f64; JOINTS],
    /// How fast it goes, in metres per second, and how fast its joints do.
    speed: f64,
    turns: f64,
    lifts: f64,
    /// How long it has been at rest, in seconds.
    still_s: f64,
    seen: u64,
}

/// What is remembered of the machines near by.
#[derive(Default)]
pub(super) struct Machines {
    heard: BTreeMap<NetId, Heard>,
    frame: u64,
}

/// How hard a joint works, from 0 to 1, as fast as it goes.
fn effort(fast: f64) -> f32 {
    let (least, most) = JOINT_M_S;
    ((fast as f32 - least) / (most - least)).clamp(0.0, 1.0)
}

/// How much a machine is heard at: its motor, and what lifts.
fn sounds_of(kind: MachineKind, heard: &Heard) -> [Option<Sounding>; 2] {
    let (least, _) = JOINT_M_S;
    let (turns, lifts) = (effort(heard.turns), effort(heard.lifts));
    let is_lifting = heard.lifts as f32 > least;
    let winch = |louder_db: f32, pitch: f32| {
        let pitch = pitch * (0.8 + 0.4 * lifts);
        is_lifting.then(|| {
            Sounding::here(Recipe::Winch)
                .louder(louder_db)
                .pitched(pitch)
        })
    };
    match kind {
        MachineKind::Digger => {
            let (idle, more) = DIGGER_RPM;
            let works = turns.max(lifts).max((heard.speed as f32 / 2.0).min(1.0));
            let engine = (heard.still_s < RUNS_ON_S).then(|| diesel(idle + more * works));
            [engine.map(|it| it.louder(SMALL_DB)), winch(RAMS_DB, 0.6)]
        }
        MachineKind::Forklift | MachineKind::PalletTruck => {
            let rolls = heard.speed > 0.08;
            let motor = rolls.then(|| motor(heard.speed as f32 * 2.0).louder(SMALL_DB));
            [motor, winch(SMALL_DB, 1.2)]
        }
        MachineKind::QuayCrane | MachineKind::TowerCrane => {
            let is_large = kind == MachineKind::TowerCrane;
            let louder_db = if is_large { LARGE_DB } else { SMALL_DB };
            let turning = heard.turns as f32 > least * 0.5;
            let motor = turning.then(|| motor(3.0 + 8.0 * turns).louder(louder_db));
            [motor, winch(louder_db, if is_large { 0.75 } else { 1.0 })]
        }
    }
}

impl Machines {
    /// Sounds all of them.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        self.frame += 1;
        let ear = scene.ear.translation;
        let elapsed_s = scene.elapsed_s.max(1e-4);
        let share = 1.0 - (-elapsed_s / STEADIES_S).exp();
        for entity in &scene.snapshot.entities {
            let Some((kind, told)) = machine_of(entity) else {
                continue;
            };
            let (at, joints) = (entity.transform.translation, told.joints());
            let from = match hangs_from(kind, &joints) {
                // What moves is up there.
                Some(tip) if kind == MachineKind::TowerCrane => {
                    at + entity.transform.rotation.as_dquat() * tip
                }
                _ => at,
            };
            if from.distance(ear) > WITHIN_M {
                continue;
            }
            let heard = self.heard.entry(entity.id).or_insert(Heard {
                at,
                joints,
                speed: 0.0,
                turns: 0.0,
                lifts: 0.0,
                still_s: f64::INFINITY,
                seen: 0,
            });
            let went = |joint: usize| {
                // The line of a crane is less than nothing long while something hangs there, and
                // an arm that has gone all the way round begins again.
                let off = (joints[joint].abs() - heard.joints[joint].abs()).abs();
                if off > 1.0 { 0.0 } else { off / elapsed_s }
            };
            let (turns, lifts) = match kind {
                MachineKind::Forklift | MachineKind::PalletTruck => (0.0, went(0)),
                MachineKind::Digger => (went(0), went(1).max(went(2)).max(went(3))),
                MachineKind::QuayCrane | MachineKind::TowerCrane => {
                    (went(0).max(went(1) * 0.3), went(2))
                }
            };
            let speed = at.distance(heard.at) / elapsed_s;
            let speed = if speed > 20.0 { 0.0 } else { speed };
            heard.speed += (speed - heard.speed) * share;
            heard.turns += (turns - heard.turns) * share;
            heard.lifts += (lifts - heard.lifts) * share;
            let (least, _) = JOINT_M_S;
            let moves = heard.speed.max(heard.turns).max(heard.lifts) > f64::from(least);
            heard.still_s = if moves {
                0.0
            } else {
                heard.still_s + elapsed_s
            };
            (heard.at, heard.joints, heard.seen) = (at, joints, self.frame);
            let names = ["machine", "machine lifts"];
            for (name, sounding) in names.into_iter().zip(sounds_of(kind, heard)) {
                if let Some(sounding) = sounding {
                    let from = Some((from, ow_math::Vec3::ZERO));
                    mixer.hold((name, entity.id.0), Sounding { from, ..sounding });
                }
            }
        }
        let frame = self.frame;
        self.heard.retain(|_, heard| heard.seen == frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_is_heard_while_it_works_and_a_digger_a_little_longer() {
        let still = Heard {
            at: DVec3::ZERO,
            joints: [0.0; JOINTS],
            speed: 0.0,
            turns: 0.0,
            lifts: 0.0,
            still_s: 60.0,
            seen: 1,
        };
        for kind in MachineKind::ALL {
            let quiet = sounds_of(kind, &still);
            assert!(quiet.iter().all(Option::is_none), "{kind:?}");
            let lifts = Heard {
                lifts: 0.5,
                still_s: 0.0,
                ..still
            };
            assert!(sounds_of(kind, &lifts)[1].is_some(), "{kind:?}");
        }
        let rests = Heard {
            still_s: 5.0,
            ..still
        };
        assert!(sounds_of(MachineKind::Digger, &rests)[0].is_some());
        assert!(sounds_of(MachineKind::Forklift, &rests)[0].is_none());
    }
}
