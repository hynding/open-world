//! How the people of the town look: the same whoever meets them, wherever and however often.

use super::{Town, given};
use ow_agents::Identity;
use ow_entity::{Entity, World};
use ow_math::Vec3;
use ow_session::{Age, Appearance, Feature, Frame, Guise, Print, StandIn};

/// Given names that most often go with one frame or the other. The rest go with either.
const CURVED: [&str; 26] = [
    "Ana", "Carla", "Elena", "Grace", "Imani", "Keiko", "Maya", "Priya", "Rosa", "Tara", "Uma",
    "Ximena", "Zoe", "Bianca", "Fiona", "Hana", "Jade", "Lena", "Nia", "Cleo", "Ines", "June",
    "Nell", "Odile", "Marisol", "Tamsin",
];
const BROAD: [&str; 22] = [
    "Ben", "Dev", "Farid", "Hiro", "Jonas", "Luis", "Omar", "Victor", "Yusuf", "Andre", "Cole",
    "Emeka", "Gabe", "Ivan", "Kofi", "Mateo", "Milo", "Theo", "Vern", "Wes", "Dex", "Ivo",
];
/// From which age on somebody looks middle-aged, and old, in years.
const AGES: (u8, u8) = (36, 61);
/// Sets the numbers that looks follow from apart from those that lives do.
const LOOKS_SALT: u64 = 0x6f31_9b1d_52c4_e07a;

/// How somebody looks, by who they are.
pub(in crate::play::server) fn guise_of(who: &Identity) -> Guise {
    let number = who.seed ^ LOOKS_SALT;
    let name = given(who);
    let frame = if CURVED.contains(&name) || (!BROAD.contains(&name) && number.is_multiple_of(2)) {
        Frame::Curved
    } else {
        Frame::Broad
    };
    let age = match who.age {
        years if years < AGES.0 => Age::Young,
        years if years < AGES.1 => Age::Middle,
        _ => Age::Old,
    };
    Guise::invented_as(number, frame, age).in_some_color(number >> 7)
}

/// The size of somebody who looks so, out of that of most people in metres.
pub(in crate::play::server) fn sized(size: Vec3, guise: &Guise) -> Vec3 {
    Vec3::new(size.x, size.y * guise.height_share(), size.z)
}

/// The colour of the top of somebody who looks so.
pub(in crate::play::server) fn top_of(guise: &Guise) -> [f32; 4] {
    let [red, green, blue] = guise.top_color().unwrap_or([0.5; 3]);
    [red, green, blue, 1.0]
}

/// Gives somebody the looks that are theirs.
pub(in crate::play::server) fn put_on(world: &mut World, entity: Entity, guise: Guise) {
    // An entity that has gone needs none.
    let _ = world.insert(entity, guise);
}

impl Town {
    /// Has everybody who has come out since the last time look like who they are.
    pub(super) fn dress(&self, world: &mut World) {
        for person in &self.people {
            if world.get::<Guise>(person.entity).is_some() {
                continue;
            }
            let guise = guise_of(&person.identity);
            let guise = if person.runs {
                guise.for_a_run()
            } else {
                guise
            };
            // Whoever wears what somebody gave them wears it plain.
            let own = top_of(&guise);
            let is_given = matches!(
                world.get::<Appearance>(person.entity),
                Some(Appearance::Figure { color, .. }) if *color != own
            );
            let guise = if is_given {
                guise
                    .with(Feature::TopColor, 0)
                    .with(Feature::Print, Print::Plain as u8)
            } else {
                guise
            };
            put_on(world, person.entity, guise);
        }
        for unit in &self.shops {
            for entity in unit.entities.iter().chain(&unit.at_work) {
                let is_keeper = matches!(
                    world.get::<Appearance>(*entity),
                    Some(Appearance::Figure {
                        kind: StandIn::Person,
                        ..
                    })
                );
                if !is_keeper || world.get::<Guise>(*entity).is_some() {
                    continue;
                }
                let guise = guise_of(&unit.keeper);
                if let Some(Appearance::Figure { size, .. }) = world.get_mut::<Appearance>(*entity)
                {
                    *size = sized(*size, &guise);
                }
                put_on(world, *entity, guise);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_agents::identity;

    #[test]
    fn people_look_as_their_names_and_years_say() {
        let mut heights = Vec::new();
        for seed in 0..400 {
            let who = identity(seed);
            let guise = guise_of(&who);
            assert_eq!(guise, guise_of(&identity(seed)), "{} changed", who.name);
            if CURVED.contains(&given(&who)) {
                assert_eq!(guise.frame(), Frame::Curved, "{}", who.name);
            }
            if BROAD.contains(&given(&who)) {
                assert_ne!(guise.frame(), Frame::Curved, "{}", who.name);
            }
            assert_eq!(who.age >= AGES.1, guise.age() == Age::Old);
            heights.push(sized(Vec3::new(0.6, 1.8, 0.6), &guise).y);
        }
        let low = heights.iter().copied().fold(f32::MAX, f32::min);
        let high = heights.iter().copied().fold(0.0, f32::max);
        assert!(
            low > 1.5 && high < 1.95 && high - low > 0.25,
            "{low} {high}"
        );
    }
}
