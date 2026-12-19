//! Who a person is.

use ow_math::SeededRng;

/// What a person does for a living.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Occupation {
    /// Works in an office or from home.
    Office,
    /// Works in a shop, a cafe or a restaurant.
    ShopStaff,
    /// At school or college.
    Student,
    /// No longer working.
    Retired,
    /// Visiting the area.
    Visitor,
    /// Works outdoors: building, gardening, deliveries, the beach.
    Outdoor,
}

/// The few traits that bias what a person does and says, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Traits {
    /// How readily they take a risk or stand their ground.
    pub boldness: f64,
    /// How warmly they treat a stranger.
    pub friendliness: f64,
    /// How long they will wait or put up with something.
    pub patience: f64,
}

/// One invented person.
#[derive(Debug, Clone, PartialEq)]
pub struct Identity {
    /// The seed the person was made from.
    pub seed: u64,
    /// Given name and family name.
    pub name: String,
    /// Age in years.
    pub age: u8,
    /// What they do.
    pub occupation: Occupation,
    /// What they are like.
    pub traits: Traits,
    /// The speed they walk at, in metres per second.
    pub walking_m_s: f64,
}

const GIVEN: [&str; 40] = [
    "Ana", "Ben", "Carla", "Dev", "Elena", "Farid", "Grace", "Hiro", "Imani", "Jonas", "Keiko",
    "Luis", "Maya", "Noor", "Omar", "Priya", "Quinn", "Rosa", "Sam", "Tara", "Uma", "Victor",
    "Wen", "Ximena", "Yusuf", "Zoe", "Andre", "Bianca", "Cole", "Dara", "Emeka", "Fiona", "Gabe",
    "Hana", "Ivan", "Jade", "Kofi", "Lena", "Mateo", "Nia",
];
const FAMILY: [&str; 40] = [
    "Alder",
    "Brook",
    "Castell",
    "Dunmore",
    "Ellery",
    "Fairlane",
    "Garrow",
    "Holt",
    "Ibarra",
    "Jessup",
    "Kessler",
    "Lindqvist",
    "Marlow",
    "Nakano",
    "Okafor",
    "Pellin",
    "Quill",
    "Rivas",
    "Sorrel",
    "Tamsin",
    "Underhill",
    "Vance",
    "Whitlow",
    "Yarrow",
    "Zamora",
    "Ashby",
    "Belmar",
    "Corwin",
    "Delacroix",
    "Eastman",
    "Fennel",
    "Greer",
    "Hadley",
    "Iverson",
    "Jardine",
    "Kimura",
    "Lowry",
    "Mendel",
    "Norcross",
    "Oyelaran",
];

/// The person made from a seed. The same seed always gives the same person.
pub fn identity(seed: u64) -> Identity {
    let mut rng = SeededRng::new(seed).fork(7);
    let name = format!(
        "{} {}",
        GIVEN[rng.index(GIVEN.len())],
        FAMILY[rng.index(FAMILY.len())]
    );
    // Shares loosely after the area's census: mostly working adults, with
    // students, retired people and visitors.
    let roll = rng.next_f64();
    let (occupation, youngest, oldest) = if roll < 0.34 {
        (Occupation::Office, 23.0, 64.0)
    } else if roll < 0.50 {
        (Occupation::ShopStaff, 18.0, 60.0)
    } else if roll < 0.62 {
        (Occupation::Student, 16.0, 26.0)
    } else if roll < 0.78 {
        (Occupation::Retired, 65.0, 88.0)
    } else if roll < 0.92 {
        (Occupation::Visitor, 18.0, 75.0)
    } else {
        (Occupation::Outdoor, 20.0, 62.0)
    };
    let age = rng.range(youngest, oldest);
    // Walking speed falls with age past sixty, around a usual 1.35 m/s.
    let slowing = ((age - 60.0) / 30.0).clamp(0.0, 1.0) * 0.35;
    Identity {
        seed,
        name,
        age: age as u8,
        occupation,
        traits: Traits {
            boldness: rng.next_f64(),
            friendliness: rng.next_f64(),
            patience: rng.next_f64(),
        },
        walking_m_s: rng.range(1.15, 1.55) - slowing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_same_seed_gives_the_same_person_and_people_differ() {
        assert_eq!(identity(42), identity(42));
        let people: Vec<Identity> = (0..500).map(identity).collect();
        let names: BTreeSet<&str> = people.iter().map(|p| p.name.as_str()).collect();
        assert!(names.len() > 380, "{} names in 500", names.len());
        for person in &people {
            assert!((16..=88).contains(&person.age), "{person:?}");
            assert!((0.75..=1.55).contains(&person.walking_m_s), "{person:?}");
            if person.occupation == Occupation::Retired {
                assert!(person.age >= 65);
            }
        }
        // Every occupation turns up.
        let kinds: BTreeSet<u8> = people.iter().map(|p| p.occupation as u8).collect();
        assert_eq!(kinds.len(), 6);
    }
}
