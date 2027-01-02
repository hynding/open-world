//! What is heard of people who exercise together: their breath and their feet. Who leads them is
//! heard by what the server says.

use super::mixer::{Mixer, Sounding};
use super::scene::SoundScene;
use ow_math::DVec3;
use ow_session::{Appearance, StandIn};
use ow_sound::Recipe;

/// How far off people who exercise are heard, in metres.
const WITHIN_M: f64 = 30.0;
/// How many people the breath and the feet were made of.
const BREATHING: f32 = 5.0;
const JUMPING: f32 = 4.0;
/// How much faster and louder, in decibels, people breathe who push themselves up than who hold
/// still.
const HARD_PITCH: f32 = 1.45;
const HARD_DB: f32 = 5.0;

/// Where several people are on the whole, and how much louder they are than as many as a sound
/// was made for, in decibels.
fn together(people: &[DVec3], made_for: f32) -> Option<(DVec3, f32)> {
    let sum = people.iter().fold(DVec3::ZERO, |sum, at| sum + *at);
    (!people.is_empty()).then(|| {
        let many = people.len() as f32;
        let many_db = 10.0 * (many / made_for).log10();
        (sum / people.len() as f64, many_db.clamp(-8.0, 4.0))
    })
}

/// Sounds all of it.
pub(super) fn sound(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let ear = scene.ear.translation;
    let (mut calm, mut hard, mut jump) = (Vec::new(), Vec::new(), Vec::new());
    for entity in &scene.snapshot.entities {
        let Appearance::Figure { kind, .. } = entity.appearance else {
            continue;
        };
        let who = match kind {
            StandIn::YogaReaching
            | StandIn::YogaTree
            | StandIn::YogaWarrior
            | StandIn::YogaDownDog
            | StandIn::YogaSeated => &mut calm,
            StandIn::Squatting | StandIn::PushingUp => &mut hard,
            StandIn::StarJumping => &mut jump,
            _ => continue,
        };
        let at = entity.transform.translation;
        if at.distance(ear) < WITHIN_M {
            who.push(at);
        }
    }
    if let Some((at, many_db)) = together(&calm, BREATHING) {
        let breaths = Sounding::at(Recipe::Breaths, at).louder(many_db);
        mixer.hold(("breaths", 0), breaths);
    }
    if let Some((at, many_db)) = together(&hard, BREATHING) {
        let breaths = Sounding::at(Recipe::Breaths, at).louder(many_db + HARD_DB);
        mixer.hold(("breaths", 1), breaths.pitched(HARD_PITCH));
    }
    if let Some((at, many_db)) = together(&jump, JUMPING) {
        let feet = Sounding::at(Recipe::JumpFeet, at).louder(many_db);
        mixer.hold(("jump feet", 0), feet);
    }
}
