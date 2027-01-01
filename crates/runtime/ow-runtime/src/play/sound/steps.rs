//! Footsteps: what somebody treads on, and what they have on their feet.
//!
//! The ground makes one part of a step and the shoe another, and each is louder, softer, higher
//! or lower for the other. So every shoe is heard on every ground without a sound made for each
//! two.

use super::mixer::Sounding;
use super::scene::Underfoot;
use crate::body::Looks;
use ow_session::{Appearance, Footwear, ReplicatedEntity};
use ow_sound::Recipe;

/// Ground wetter than this splashes underfoot, 0 to 1.
pub(super) const SPLASHES_FROM: f64 = 0.55;
/// A shoe is heard so much less in a puddle, in decibels.
const IN_WATER_DB: f32 = -7.0;
/// One step in so many squeaks, in rubber on a smooth floor.
const SQUEAKS_ONE_IN: u32 = 11;

/// What is under a foot, as far as shoes are heard on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gives {
    /// Stone, tiles and boards.
    Nothing,
    /// Sand, and earth with grass on it.
    Way,
    /// A puddle, or the water of a creek.
    Water,
}

fn ground(underfoot: Underfoot, wetness: f64, is_in_creek: bool) -> (Recipe, Gives) {
    match underfoot {
        Underfoot::Sand | Underfoot::Grass | Underfoot::Rock if is_in_creek => {
            (Recipe::StepWet, Gives::Water)
        }
        Underfoot::Boards => (Recipe::StepBoards, Gives::Nothing),
        Underfoot::Sand => (Recipe::StepSand, Gives::Way),
        Underfoot::Paving | Underfoot::Grass if wetness > SPLASHES_FROM => {
            (Recipe::StepWet, Gives::Water)
        }
        Underfoot::Paving => (Recipe::StepPaving, Gives::Nothing),
        Underfoot::Grass => (Recipe::StepGrass, Gives::Way),
        // The rain does not come in to a cave.
        Underfoot::Rock => (Recipe::StepStone, Gives::Nothing),
        Underfoot::Floor => (Recipe::StepFloor, Gives::Nothing),
    }
}

/// What a shoe does to the sound of the ground, in decibels and as a pitch, and the sound of the
/// shoe itself there with how much louder it is than it was made.
type Tread = ((f32, f32), Option<(Recipe, f32)>);

fn tread(footwear: Footwear, gives: Gives) -> Tread {
    use Footwear as F;
    use Gives as G;
    match (footwear, gives) {
        // Rubber takes the edge off.
        (F::Trainers, G::Nothing) => ((-2.0, 0.86), None),
        (F::Trainers, _) => ((0.0, 1.0), None),
        (F::Leather, G::Nothing) => ((0.0, 1.0), Some((Recipe::LeatherHeel, -1.0))),
        (F::Leather, _) => ((1.0, 1.05), None),
        (F::Boots, G::Nothing) => ((1.0, 0.78), Some((Recipe::BootThud, 0.0))),
        (F::Boots, _) => ((3.0, 0.84), Some((Recipe::BootThud, -9.0))),
        (F::Heels, G::Nothing) => ((-6.0, 1.2), Some((Recipe::HeelClick, -3.0))),
        (F::Heels, _) => ((-2.0, 1.15), None),
        (F::Sandals, G::Nothing) => ((-4.0, 0.95), Some((Recipe::SandalSlap, 0.0))),
        (F::Sandals, _) => ((-2.0, 1.0), Some((Recipe::SandalSlap, -3.0))),
        (F::Bare, G::Nothing) => ((-16.0, 0.8), Some((Recipe::BarePat, 0.0))),
        (F::Bare, _) => ((-3.0, 0.9), None),
    }
}

/// One step: what is heard of the ground, and of the shoe if it has a sound there. `nth` is the
/// number of the step, or anything that differs from one to the next.
pub(super) fn step(
    footwear: Footwear,
    (underfoot, wetness, is_in_creek): (Underfoot, f64, bool),
    nth: u32,
) -> impl Iterator<Item = Sounding> {
    let (recipe, gives) = ground(underfoot, wetness, is_in_creek);
    let ((louder_db, pitch), shoe) = tread(footwear, gives);
    let in_water_db = if gives == Gives::Water {
        IN_WATER_DB
    } else {
        0.0
    };
    let squeaks = footwear == Footwear::Trainers
        && underfoot == Underfoot::Floor
        && nth.wrapping_mul(0x9e37_79b9).is_multiple_of(SQUEAKS_ONE_IN);
    let squeak = squeaks.then(|| Sounding::here(Recipe::SoleSqueak));
    [
        Some(Sounding::here(recipe).louder(louder_db).pitched(pitch)),
        shoe.map(|(recipe, louder_db)| Sounding::here(recipe).louder(louder_db + in_water_db)),
        squeak,
    ]
    .into_iter()
    .flatten()
}

/// What somebody has on their feet, as they are drawn.
pub(super) fn worn_by(entity: &ReplicatedEntity) -> Footwear {
    let Appearance::Figure { color, size, .. } = &entity.appearance else {
        return Footwear::Trainers;
    };
    Looks::with_guise(entity.id.0, entity.guise)
        .dressed_in(*color)
        .as_tall_as(size.y)
        .footwear()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sound::louder_together_db;

    fn loud_db(footwear: Footwear, underfoot: Underfoot) -> f32 {
        step(footwear, (underfoot, 0.0, false), 1)
            .map(|part| part.level_db)
            .fold(f32::NEG_INFINITY, louder_together_db)
    }

    #[test]
    fn hard_shoes_are_louder_than_soft_ones_and_bare_feet_are_softest() {
        for hard in [Underfoot::Paving, Underfoot::Floor, Underfoot::Boards] {
            let of = |footwear| loud_db(footwear, hard);
            assert!(of(Footwear::Bare) + 5.0 < of(Footwear::Trainers));
            assert!(of(Footwear::Trainers) < of(Footwear::Leather));
            assert!(of(Footwear::Leather) < of(Footwear::Heels));
            assert!(of(Footwear::Trainers) < of(Footwear::Boots));
        }
    }

    #[test]
    fn heels_click_on_what_is_hard_only_and_not_as_much_in_a_puddle() {
        let heels = |underfoot, wetness| {
            step(Footwear::Heels, (underfoot, wetness, false), 1)
                .find(|part| part.recipe == Recipe::HeelClick)
                .is_some()
        };
        assert!(heels(Underfoot::Paving, 0.0) && heels(Underfoot::Boards, 0.9));
        assert!(!heels(Underfoot::Sand, 0.0) && !heels(Underfoot::Paving, 0.9));
        let slap = |wetness| {
            step(Footwear::Sandals, (Underfoot::Paving, wetness, false), 1)
                .find(|part| part.recipe == Recipe::SandalSlap)
                .map(|part| part.level_db)
        };
        assert!(slap(0.9) < slap(0.0));
    }

    #[test]
    fn rubber_squeaks_now_and_then_on_a_floor_and_nowhere_else() {
        let squeaks = |footwear, underfoot| {
            (0..1_100)
                .filter(|nth| {
                    step(footwear, (underfoot, 0.0, false), *nth)
                        .any(|part| part.recipe == Recipe::SoleSqueak)
                })
                .count()
        };
        assert!((60..140).contains(&squeaks(Footwear::Trainers, Underfoot::Floor)));
        assert_eq!(squeaks(Footwear::Trainers, Underfoot::Paving), 0);
        assert_eq!(squeaks(Footwear::Bare, Underfoot::Floor), 0);
    }
}
