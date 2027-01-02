//! What is heard where people line up to see something, and of the arms that close a way: the
//! cowbells at a race, the cameras at a red carpet, the motor of a barrier.

use super::mixer::{Mixer, Sounding};
use super::scene::SoundScene;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_session::{Appearance, ReplicatedEntity, StandIn};
use ow_sound::Recipe;
use std::collections::BTreeMap;

/// How far off an arm is heard to move, in metres.
const ARM_WITHIN_M: f64 = 45.0;
/// An arm that turns faster than this moves, in radians a second.
const ARM_MOVES_RAD_S: f64 = 0.05;
/// What the server sends does not come with every frame: an arm moves on for so long after it
/// was last seen to, in seconds. One that has moved for so long stops with a knock.
const ARM_MOVES_ON_S: f64 = 0.12;
const ARM_KNOCKS_AFTER_S: f64 = 0.4;
/// How much quieter than two pieces of steel that is, in decibels, and how much higher.
const ARM_KNOCK_DB: f32 = -18.0;
const ARM_KNOCK_PITCH: f32 = 1.3;
/// How far off the cowbells at a race and the cameras at a red carpet are heard, in metres.
const BELLS_WITHIN_M: f64 = 150.0;
const CAMERAS_WITHIN_M: f64 = 40.0;
/// How far from the arch of a race those who watch stand at most, and how far those with cameras
/// stand from the guests, in metres.
const BY_ARCH_M: f64 = 32.0;
const BY_GUESTS_M: f64 = 14.0;
/// How many jump about while the bells are as loud as they were made, and how many cameras there
/// are for that.
const BELLS_FOR: f32 = 4.0;
const CAMERAS_FOR: f32 = 5.0;
/// So many who run near each other are heard as one crowd of feet, and how many there are while
/// that is as loud as it was made.
const MANY_FROM: usize = 5;
const FEET_FOR: f32 = 15.0;
/// How far off those who clap are heard, how near somebody who runs has to be to them, in
/// metres, and how many clap while it is as loud as it was made.
const CLAPS_WITHIN_M: f64 = 60.0;
const BY_RUNNERS_M: f64 = 16.0;
const CLAPS_FOR: f32 = 12.0;
/// How often those at a red carpet may cheer, in seconds, and how likely it is that they do.
const CHEERS_EVERY_S: f64 = 7.0;
const CHEERS_CHANCE: f64 = 0.55;
const CHEER_SALT: u64 = 0x6368_6565;

/// The arm of a barrier, as it was last seen.
#[derive(Debug, Clone, Copy)]
struct Arm {
    points: Vec3,
    /// How long it still counts as moving, and how long it has moved so far, in seconds.
    moves_on_s: f64,
    moved_s: f64,
    seen: u64,
}

/// What is remembered of it from frame to frame.
#[derive(Default)]
pub(super) struct Gatherings {
    frame: u64,
    arms: BTreeMap<u64, Arm>,
}

/// Where the figures of a kind near by are, in Earth-centred metres.
fn places(scene: &SoundScene<'_>, wanted: StandIn, within_m: f64) -> Vec<DVec3> {
    let ear = scene.ear.translation;
    let all = scene.snapshot.entities.iter();
    all.filter(|entity| {
        matches!(entity.appearance, Appearance::Figure { kind, .. } if kind == wanted)
            && entity.id != scene.own
    })
    .map(|entity| entity.transform.translation)
    .filter(|at| at.distance(ear) < within_m)
    .collect()
}

/// The middle of some places, if there are any.
fn middle_of(places: &[DVec3]) -> Option<DVec3> {
    let first = *places.first()?;
    // From the first of them, so that nothing is lost in the size of the Earth.
    let sum = (places.iter()).fold(DVec3::ZERO, |sum, at| sum + (*at - first));
    Some(first + sum / places.len() as f64)
}

/// How much louder so many are than as many as a sound was made for, in decibels.
fn many_db(many: usize, made_for: f32) -> f32 {
    (10.0 * (many as f32 / made_for).log10()).clamp(-6.0, 4.0)
}

impl Gatherings {
    /// Sounds all of it, given where those are who run near by, in Earth-centred metres.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, running: &[DVec3], mixer: &mut Mixer) {
        self.frame += 1;
        let ear = scene.ear.translation;
        for entity in &scene.snapshot.entities {
            let at = entity.transform.translation;
            if let Appearance::Figure {
                kind: StandIn::CrossingArm,
                ..
            } = entity.appearance
                && at.distance(ear) < ARM_WITHIN_M
            {
                self.arm(entity, scene.elapsed_s, mixer);
            }
        }
        let frame = self.frame;
        self.arms.retain(|_, arm| arm.seen == frame);
        race(scene, mixer);
        runners(scene, running, mixer);
        red_carpet(scene, mixer);
    }

    /// The motor of a barrier while its arm goes up or down, and the knock as it stops.
    fn arm(&mut self, entity: &ReplicatedEntity, elapsed_s: f64, mixer: &mut Mixer) {
        let (id, at) = (entity.id.0, entity.transform.translation);
        let points = entity.transform.rotation.rotate(Vec3::X);
        let frame = self.frame;
        let arm = self.arms.entry(id).or_insert(Arm {
            points,
            moves_on_s: 0.0,
            moved_s: 0.0,
            seen: frame,
        });
        arm.seen = frame;
        let turned_rad = f64::from((points - arm.points).length());
        arm.points = points;
        if turned_rad > ARM_MOVES_RAD_S * elapsed_s {
            arm.moves_on_s = ARM_MOVES_ON_S;
        } else {
            arm.moves_on_s -= elapsed_s;
        }
        if arm.moves_on_s > 0.0 {
            arm.moved_s += elapsed_s;
            mixer.hold(("arm", id), Sounding::at(Recipe::ArmMotor, at));
        } else if std::mem::take(&mut arm.moved_s) > ARM_KNOCKS_AFTER_S {
            let knock = Sounding::at(Recipe::Clank, at).louder(ARM_KNOCK_DB);
            mixer.once(knock.pitched(ARM_KNOCK_PITCH));
        }
    }
}

/// The cowbells of those who watch a race and jump about.
fn race(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let arches = places(scene, StandIn::RaceArch, BELLS_WITHIN_M);
    if arches.is_empty() {
        return;
    }
    let mut watchers = places(scene, StandIn::Dancing, BELLS_WITHIN_M);
    watchers.retain(|at| arches.iter().any(|arch| arch.distance(*at) < BY_ARCH_M));
    if let Some(at) = middle_of(&watchers) {
        let more_db = many_db(watchers.len(), BELLS_FOR);
        mixer.hold(
            ("cowbells", 0),
            Sounding::at(Recipe::Cowbells, at).louder(more_db),
        );
    }
}

/// The feet of many who run together, and those along their way who clap for them.
fn runners(scene: &SoundScene<'_>, running: &[DVec3], mixer: &mut Mixer) {
    if running.len() < MANY_FROM {
        return;
    }
    let Some(middle) = middle_of(running) else {
        return;
    };
    let more_db = many_db(running.len(), FEET_FOR);
    let feet = Sounding::at(Recipe::ManyFeet, middle).louder(more_db);
    mixer.hold(("many feet", 0), feet);
    let mut watchers = places(scene, StandIn::Dancing, CLAPS_WITHIN_M);
    watchers.extend(places(scene, StandIn::Filming, CLAPS_WITHIN_M));
    watchers.retain(|at| running.iter().any(|one| one.distance(*at) < BY_RUNNERS_M));
    if let Some(at) = middle_of(&watchers) {
        let more_db = many_db(watchers.len(), CLAPS_FOR);
        let claps = Sounding::at(Recipe::Clapping, at).louder(more_db);
        mixer.hold(("clapping", 0), claps);
    }
}

/// The cameras along a red carpet while guests go by, and those who cheer them.
fn red_carpet(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let guests = places(scene, StandIn::Gowned, CAMERAS_WITHIN_M + BY_GUESTS_M);
    if guests.is_empty() {
        return;
    }
    let by_guests = |at: &DVec3| guests.iter().any(|guest| guest.distance(*at) < BY_GUESTS_M);
    let mut cameras = places(scene, StandIn::Filming, CAMERAS_WITHIN_M);
    cameras.retain(by_guests);
    if let Some(at) = middle_of(&cameras) {
        let more_db = many_db(cameras.len(), CAMERAS_FOR);
        mixer.hold(
            ("cameras", 0),
            Sounding::at(Recipe::Cameras, at).louder(more_db),
        );
    }
    let mut fans = places(scene, StandIn::Dancing, BELLS_WITHIN_M);
    fans.retain(by_guests);
    let turn = (scene.seconds / CHEERS_EVERY_S).floor().max(0.0);
    let mut rng = SeededRng::new(CHEER_SALT).fork(turn as u64);
    let at_s = (turn + rng.range(0.0, 0.9)) * CHEERS_EVERY_S;
    let is_now = (scene.seconds - scene.elapsed_s..scene.seconds).contains(&at_s);
    if is_now
        && rng.chance(CHEERS_CHANCE)
        && let Some(at) = middle_of(&fans)
    {
        mixer.once(Sounding::at(Recipe::Cheer, at));
    }
}
