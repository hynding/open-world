//! The kinds of wild plant, and how each looks through the year.

use crate::{Community, Season};
use ow_math::lerp;

/// The general shape of a plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlantForm {
    /// A trunk under a crown of several lobes.
    Tree,
    /// A rounded mass of leaf down to the ground.
    Shrub,
    /// Leaves flat along the ground.
    Mat,
    /// Blades from one root, bending outward.
    Tuft,
    /// Tall, upright blades.
    Reed,
    /// Stiff spikes from one point, with a tall stalk when in flower.
    Rosette,
}

/// A kind of wild plant of the Santa Monica Mountains and their coast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlantKind {
    /// Coast live oak, evergreen.
    LiveOak,
    /// Western sycamore, bare in winter.
    Sycamore,
    /// California bay laurel, evergreen.
    BayLaurel,
    /// Arroyo willow, bare in midwinter.
    Willow,
    /// Mule fat, a willowy shrub of creek beds.
    MuleFat,
    /// Cattail, reeds in standing water.
    Cattail,
    /// Western poison oak: red in autumn, bare in winter.
    PoisonOak,
    /// Chamise, the commonest chaparral shrub.
    Chamise,
    /// Bigpod ceanothus, white with flower at winter's end.
    Ceanothus,
    /// Eastwood's manzanita.
    Manzanita,
    /// Toyon, with red berries at Christmas.
    Toyon,
    /// Scrub oak.
    ScrubOak,
    /// Laurel sumac.
    LaurelSumac,
    /// Chaparral yucca, which sends up a tall white stalk.
    Yucca,
    /// Lemonade berry.
    LemonadeBerry,
    /// California sagebrush, soft and grey, which drops leaf in drought.
    Sagebrush,
    /// California buckwheat, whose flower heads dry to rust.
    Buckwheat,
    /// Black sage.
    BlackSage,
    /// California brittlebush, covered in yellow daisies in spring.
    Brittlebush,
    /// Black mustard, a weed that turns hills yellow in a wet spring.
    Mustard,
    /// Wild oats and other annual grass.
    WildOats,
    /// California poppy.
    Poppy,
    /// Red sand verbena.
    SandVerbena,
    /// American dune grass.
    DuneGrass,
    /// Sea fig, the ice plant that covers bluffs and dunes.
    IcePlant,
}

/// How a plant looks at one time of year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The colour of its leaves, as linear red, green and blue.
    pub leaf: [f32; 3],
    /// How much of its leaf it carries, 0 to 1.
    pub leafiness: f64,
    /// The colour of its flowers or berries, as linear red, green and blue.
    pub bloom: [f32; 3],
    /// How much it is in flower or berry, 0 to 1.
    pub blooming: f64,
}

/// The colour of straw and of dead leaf, as sRGB bytes.
const STRAW: [u8; 3] = [186, 160, 104];
const DRY_LEAF: [u8; 3] = [128, 110, 82];
/// How little leaf the scrub that sheds it in drought keeps.
const LEAST_SCRUB_LEAF: f64 = 0.35;
/// How far the leaf of evergreens dulls when the ground is dry.
const EVERGREEN_DULLS: f64 = 0.25;

/// A colour given as sRGB bytes, as linear light.
fn linear(srgb: [u8; 3]) -> [f32; 3] {
    srgb.map(|byte| {
        let share = f32::from(byte) / 255.0;
        if share <= 0.040_45 {
            share / 12.92
        } else {
            ((share + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// A colour part of the way from one to another.
fn mix(from: [f32; 3], to: [f32; 3], share: f64) -> [f32; 3] {
    let mut out = from;
    for (out, to) in out.iter_mut().zip(to) {
        *out = lerp(f64::from(*out), f64::from(to), share.clamp(0.0, 1.0)) as f32;
    }
    out
}

impl PlantKind {
    /// Every kind.
    pub const ALL: [PlantKind; 25] = [
        PlantKind::LiveOak,
        PlantKind::Sycamore,
        PlantKind::BayLaurel,
        PlantKind::Willow,
        PlantKind::MuleFat,
        PlantKind::Cattail,
        PlantKind::PoisonOak,
        PlantKind::Chamise,
        PlantKind::Ceanothus,
        PlantKind::Manzanita,
        PlantKind::Toyon,
        PlantKind::ScrubOak,
        PlantKind::LaurelSumac,
        PlantKind::Yucca,
        PlantKind::LemonadeBerry,
        PlantKind::Sagebrush,
        PlantKind::Buckwheat,
        PlantKind::BlackSage,
        PlantKind::Brittlebush,
        PlantKind::Mustard,
        PlantKind::WildOats,
        PlantKind::Poppy,
        PlantKind::SandVerbena,
        PlantKind::DuneGrass,
        PlantKind::IcePlant,
    ];

    /// The plant's common name.
    pub fn name(self) -> &'static str {
        match self {
            PlantKind::LiveOak => "coast live oak",
            PlantKind::Sycamore => "western sycamore",
            PlantKind::BayLaurel => "California bay laurel",
            PlantKind::Willow => "arroyo willow",
            PlantKind::MuleFat => "mule fat",
            PlantKind::Cattail => "cattail",
            PlantKind::PoisonOak => "western poison oak",
            PlantKind::Chamise => "chamise",
            PlantKind::Ceanothus => "bigpod ceanothus",
            PlantKind::Manzanita => "Eastwood's manzanita",
            PlantKind::Toyon => "toyon",
            PlantKind::ScrubOak => "scrub oak",
            PlantKind::LaurelSumac => "laurel sumac",
            PlantKind::Yucca => "chaparral yucca",
            PlantKind::LemonadeBerry => "lemonade berry",
            PlantKind::Sagebrush => "California sagebrush",
            PlantKind::Buckwheat => "California buckwheat",
            PlantKind::BlackSage => "black sage",
            PlantKind::Brittlebush => "California brittlebush",
            PlantKind::Mustard => "black mustard",
            PlantKind::WildOats => "wild oats",
            PlantKind::Poppy => "California poppy",
            PlantKind::SandVerbena => "red sand verbena",
            PlantKind::DuneGrass => "American dune grass",
            PlantKind::IcePlant => "sea fig",
        }
    }

    /// Its general shape.
    pub fn form(self) -> PlantForm {
        match self {
            PlantKind::LiveOak | PlantKind::Sycamore | PlantKind::BayLaurel | PlantKind::Willow => {
                PlantForm::Tree
            }
            PlantKind::Cattail => PlantForm::Reed,
            PlantKind::Yucca => PlantForm::Rosette,
            PlantKind::WildOats | PlantKind::DuneGrass | PlantKind::Mustard => PlantForm::Tuft,
            PlantKind::Poppy | PlantKind::SandVerbena | PlantKind::IcePlant => PlantForm::Mat,
            _ => PlantForm::Shrub,
        }
    }

    /// The smallest and the largest height of a grown one, in metres.
    pub fn height_m(self) -> (f64, f64) {
        match self {
            PlantKind::LiveOak => (6.0, 12.0),
            PlantKind::Sycamore => (10.0, 18.0),
            PlantKind::BayLaurel => (6.0, 11.0),
            PlantKind::Willow => (3.5, 7.0),
            PlantKind::MuleFat => (1.8, 3.2),
            PlantKind::Cattail => (1.5, 2.4),
            PlantKind::PoisonOak => (0.7, 1.6),
            PlantKind::Chamise => (1.2, 2.6),
            PlantKind::Ceanothus => (1.8, 3.6),
            PlantKind::Manzanita => (1.4, 2.8),
            PlantKind::Toyon => (2.2, 4.5),
            PlantKind::ScrubOak => (1.6, 3.2),
            PlantKind::LaurelSumac => (2.0, 4.0),
            PlantKind::Yucca => (0.5, 0.8),
            PlantKind::LemonadeBerry => (1.2, 2.6),
            PlantKind::Sagebrush => (0.7, 1.4),
            PlantKind::Buckwheat => (0.5, 1.0),
            PlantKind::BlackSage => (0.8, 1.6),
            PlantKind::Brittlebush => (0.6, 1.2),
            PlantKind::Mustard => (0.9, 1.9),
            PlantKind::WildOats => (0.35, 0.8),
            PlantKind::Poppy => (0.15, 0.3),
            PlantKind::SandVerbena => (0.1, 0.2),
            PlantKind::DuneGrass => (0.5, 1.0),
            PlantKind::IcePlant => (0.1, 0.18),
        }
    }

    /// How far it spreads from its middle, against its height.
    pub fn spread(self) -> f64 {
        match self {
            PlantKind::LiveOak => 0.62,
            PlantKind::Sycamore => 0.36,
            PlantKind::BayLaurel => 0.42,
            PlantKind::Willow => 0.5,
            PlantKind::MuleFat => 0.55,
            PlantKind::Cattail => 0.35,
            PlantKind::Yucca => 0.9,
            PlantKind::Mustard => 0.3,
            PlantKind::WildOats => 0.55,
            PlantKind::DuneGrass => 0.6,
            PlantKind::Poppy => 1.3,
            PlantKind::SandVerbena | PlantKind::IcePlant => 5.0,
            PlantKind::Chamise | PlantKind::Ceanothus => 0.6,
            _ => 0.75,
        }
    }

    /// What grows in a community, each with its weight against the others:
    /// first what stands over the rest, then what fills in between, then
    /// what covers the ground.
    pub(crate) fn layers(community: Community) -> [&'static [(PlantKind, f64)]; 3] {
        use PlantKind as K;
        match community {
            Community::Dune => [
                &[],
                &[(K::DuneGrass, 1.0)],
                &[
                    (K::SandVerbena, 0.4),
                    (K::IcePlant, 0.35),
                    (K::DuneGrass, 0.25),
                ],
            ],
            Community::CoastalScrub => [
                &[
                    (K::LaurelSumac, 0.5),
                    (K::LemonadeBerry, 0.4),
                    (K::Toyon, 0.1),
                ],
                &[
                    (K::Sagebrush, 0.36),
                    (K::Buckwheat, 0.24),
                    (K::BlackSage, 0.2),
                    (K::Brittlebush, 0.14),
                    (K::Yucca, 0.06),
                ],
                &[(K::WildOats, 0.8), (K::Mustard, 0.15), (K::Poppy, 0.05)],
            ],
            Community::Chaparral => [
                &[
                    (K::Ceanothus, 0.35),
                    (K::Toyon, 0.2),
                    (K::LaurelSumac, 0.2),
                    (K::ScrubOak, 0.25),
                ],
                &[
                    (K::Chamise, 0.5),
                    (K::Ceanothus, 0.16),
                    (K::Manzanita, 0.14),
                    (K::ScrubOak, 0.14),
                    (K::Yucca, 0.06),
                ],
                &[(K::WildOats, 0.7), (K::Buckwheat, 0.3)],
            ],
            Community::Grassland => [
                &[(K::LiveOak, 1.0)],
                &[(K::Mustard, 0.7), (K::Sagebrush, 0.3)],
                &[(K::WildOats, 0.86), (K::Mustard, 0.06), (K::Poppy, 0.08)],
            ],
            Community::Woodland => [
                &[
                    (K::LiveOak, 0.66),
                    (K::Sycamore, 0.16),
                    (K::BayLaurel, 0.18),
                ],
                &[
                    (K::PoisonOak, 0.45),
                    (K::Toyon, 0.3),
                    (K::LaurelSumac, 0.25),
                ],
                &[(K::WildOats, 0.8), (K::PoisonOak, 0.2)],
            ],
            Community::Creekside => [
                &[(K::Willow, 0.55), (K::Sycamore, 0.45)],
                &[(K::MuleFat, 0.6), (K::Willow, 0.15), (K::PoisonOak, 0.25)],
                &[(K::Cattail, 0.45), (K::WildOats, 0.55)],
            ],
        }
    }

    /// How much it is in flower for bees at a time of year, 0 to 1: berries and dried heads,
    /// which [`Look::blooming`] counts as well, are nothing to them.
    pub fn nectar(self, season: &Season) -> f64 {
        let blooming = self.look(season).blooming;
        match self {
            PlantKind::Toyon => 0.0,
            PlantKind::Buckwheat => blooming.min(season.during(120.0, 260.0)),
            _ => blooming,
        }
    }

    /// How it looks at a time of year, with the land as it stands.
    pub fn look(self, season: &Season) -> Look {
        let growth = &season.growth;
        let scrub = growth.scrub.clamp(0.0, 1.0);
        let grass = growth.grass.clamp(0.0, 1.0);
        // Flowers open in a good year and hardly at all in a dry one.
        let watered = 0.15 + 0.85 * scrub;

        let evergreen = |green: [u8; 3]| {
            let dull = EVERGREEN_DULLS * (1.0 - growth.subsoil.clamp(0.0, 1.0));
            (mix(linear(green), linear(DRY_LEAF), dull), 1.0)
        };
        let sheds_in_drought = |green: [u8; 3]| {
            (
                mix(linear(DRY_LEAF), linear(green), 0.25 + 0.75 * scrub),
                LEAST_SCRUB_LEAF + (1.0 - LEAST_SCRUB_LEAF) * scrub,
            )
        };
        // Leaf that turns and falls: when it starts to turn, when the last
        // is down, and when it is back in full, as days of the year.
        let sheds_in_winter =
            |green: [u8; 3], turned: [u8; 3], turns: f64, bare: f64, back: f64| {
                let past = |day: f64| (season.day_of_year - day).rem_euclid(365.25);
                let into = past(turns);
                let falls_for = (bare - turns).rem_euclid(365.25);
                let until_back = (back - turns).rem_euclid(365.25);
                if into < falls_for {
                    let share = into / falls_for;
                    let color = mix(linear(green), linear(turned), share * 2.0);
                    (color, 1.0 - (share * 2.0 - 1.0).max(0.0))
                } else if into < until_back {
                    // Buds open over the last weeks.
                    let opening = 1.0 - ((until_back - into) / 35.0).min(1.0);
                    (linear(green), opening)
                } else {
                    (linear(green), 1.0)
                }
            };
        let annual = |green: [u8; 3]| {
            (
                mix(linear(STRAW), linear(green), grass),
                0.4 + 0.6 * growth.scrub.max(grass),
            )
        };

        let (leaf, leafiness) = match self {
            PlantKind::LiveOak => evergreen([62, 78, 44]),
            PlantKind::BayLaurel => evergreen([72, 96, 48]),
            PlantKind::Chamise => evergreen([84, 98, 58]),
            PlantKind::Ceanothus => evergreen([72, 92, 56]),
            PlantKind::Manzanita => evergreen([112, 126, 92]),
            PlantKind::Toyon => evergreen([60, 88, 46]),
            PlantKind::ScrubOak => evergreen([82, 94, 60]),
            PlantKind::LaurelSumac => evergreen([98, 124, 60]),
            PlantKind::LemonadeBerry => evergreen([74, 104, 54]),
            PlantKind::Yucca => evergreen([140, 154, 128]),
            PlantKind::IcePlant => evergreen([104, 132, 66]),
            PlantKind::DuneGrass => evergreen([138, 152, 100]),
            PlantKind::SandVerbena => evergreen([104, 124, 76]),
            PlantKind::MuleFat => evergreen([104, 132, 64]),
            PlantKind::Sagebrush => sheds_in_drought([134, 146, 120]),
            PlantKind::Buckwheat => sheds_in_drought([102, 116, 74]),
            PlantKind::BlackSage => sheds_in_drought([92, 112, 70]),
            PlantKind::Brittlebush => sheds_in_drought([112, 134, 78]),
            PlantKind::Sycamore => {
                sheds_in_winter([112, 138, 64], [168, 122, 62], 300.0, 355.0, 90.0)
            }
            PlantKind::Willow => {
                sheds_in_winter([112, 142, 72], [184, 164, 76], 325.0, 365.0, 60.0)
            }
            PlantKind::PoisonOak => {
                sheds_in_winter([92, 126, 50], [146, 70, 46], 215.0, 320.0, 70.0)
            }
            PlantKind::Cattail => {
                sheds_in_winter([104, 136, 62], [170, 146, 96], 280.0, 364.0, 100.0)
            }
            PlantKind::Mustard | PlantKind::WildOats | PlantKind::Poppy => annual([104, 142, 54]),
        };

        // When it flowers or fruits, as days of the year, how much, and in
        // what colour.
        let white = [236, 232, 214];
        let yellow = [240, 206, 44];
        let (color, blooming) = match self {
            PlantKind::Ceanothus => (white, season.during(25.0, 95.0) * watered),
            PlantKind::Chamise => (white, 0.6 * season.during(115.0, 175.0) * watered),
            PlantKind::Manzanita => ([238, 206, 208], 0.5 * season.during(350.0, 75.0) * watered),
            // Red berries through Christmas.
            PlantKind::Toyon => ([188, 30, 24], season.during(310.0, 35.0)),
            PlantKind::Yucca => (white, season.during(110.0, 185.0)),
            PlantKind::LemonadeBerry => ([232, 190, 192], 0.3 * season.during(40.0, 130.0)),
            PlantKind::LaurelSumac => (white, 0.4 * season.during(150.0, 200.0)),
            PlantKind::Buckwheat => {
                // White in summer; the dry heads stay on, the colour of rust.
                let fresh = season.during(120.0, 260.0);
                let rust = season.during(200.0, 50.0);
                if fresh >= rust {
                    (white, fresh)
                } else {
                    ([140, 74, 44], rust)
                }
            }
            PlantKind::BlackSage => ([186, 180, 216], 0.5 * season.during(85.0, 165.0) * watered),
            PlantKind::Brittlebush => (yellow, season.during(45.0, 160.0) * watered),
            PlantKind::Mustard => (yellow, season.during(60.0, 155.0) * grass),
            PlantKind::Poppy => ([246, 132, 20], season.during(50.0, 145.0) * grass),
            PlantKind::SandVerbena => ([206, 60, 130], season.during(50.0, 300.0)),
            PlantKind::IcePlant => ([214, 90, 170], 0.5 * season.during(95.0, 260.0)),
            _ => (white, 0.0),
        };
        Look {
            leaf,
            leafiness: leafiness.clamp(0.0, 1.0),
            bloom: linear(color),
            blooming: blooming.clamp(0.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Growth;

    const DRY: Growth = Growth {
        topsoil: 0.05,
        subsoil: 0.15,
        grass: 0.0,
        scrub: 0.1,
    };

    fn on(day_of_year: f64, growth: Growth) -> Season {
        Season {
            day_of_year,
            growth,
        }
    }

    fn greenness(leaf: [f32; 3]) -> f32 {
        leaf[1] / leaf[0]
    }

    #[test]
    fn grass_is_green_in_spring_and_straw_in_a_dry_autumn() {
        let spring = PlantKind::WildOats.look(&Season::SPRING);
        let autumn = PlantKind::WildOats.look(&on(260.0, DRY));
        assert!(greenness(spring.leaf) > 1.5);
        assert!(greenness(autumn.leaf) < 0.9);
    }

    #[test]
    fn sycamores_are_bare_in_january_and_oaks_are_not() {
        let january = on(15.0, Growth::SPRING);
        assert_eq!(PlantKind::Sycamore.look(&january).leafiness, 0.0);
        assert_eq!(PlantKind::LiveOak.look(&january).leafiness, 1.0);
        assert_eq!(PlantKind::Sycamore.look(&on(180.0, DRY)).leafiness, 1.0);
        let november = PlantKind::Sycamore.look(&on(325.0, Growth::SPRING));
        assert!(greenness(november.leaf) < 0.8);
    }

    #[test]
    fn scrub_drops_leaf_in_drought_and_flowers_less() {
        for kind in [PlantKind::Sagebrush, PlantKind::Brittlebush] {
            let wet = kind.look(&Season::SPRING);
            let dry = kind.look(&on(100.0, DRY));
            assert!(dry.leafiness < 0.5 && wet.leafiness == 1.0, "{kind:?}");
            assert!(dry.blooming <= 0.4 * wet.blooming, "{kind:?}");
        }
    }

    #[test]
    fn each_flowers_in_its_own_season() {
        let blooms = |kind: PlantKind, day: f64| kind.look(&on(day, Growth::SPRING)).blooming;
        assert!(blooms(PlantKind::Ceanothus, 60.0) > 0.9);
        assert_eq!(blooms(PlantKind::Ceanothus, 200.0), 0.0);
        assert!(blooms(PlantKind::Toyon, 358.0) > 0.9);
        assert!(blooms(PlantKind::Mustard, 105.0) > 0.9);
        assert_eq!(blooms(PlantKind::Mustard, 250.0), 0.0);
    }

    #[test]
    fn every_kind_grows_somewhere_and_looks_sound_all_year() {
        for kind in PlantKind::ALL {
            assert!(
                Community::ALL.iter().any(|community| {
                    PlantKind::layers(*community)
                        .iter()
                        .any(|layer| layer.iter().any(|(k, _)| *k == kind))
                }),
                "{kind:?} grows nowhere"
            );
            for day in 0..365 {
                let look = kind.look(&on(f64::from(day), DRY));
                assert!((0.0..=1.0).contains(&look.leafiness));
                assert!((0.0..=1.0).contains(&look.blooming));
                for channel in look.leaf.iter().chain(&look.bloom) {
                    assert!((0.0..=1.0).contains(channel), "{kind:?}");
                }
            }
        }
    }
}
