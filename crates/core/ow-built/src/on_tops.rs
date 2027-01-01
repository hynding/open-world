//! What lies about on tables, desks and sideboards: a salad and plates, letters, keys, a pair of
//! glasses on a book.

use ow_math::SeededRng;
use ow_props::Prop;

/// A free part of the top of a piece: its middle to the right of the middle of the piece, how
/// high it is, and how far back it is, and how wide and how deep it is, in metres.
type Spot = ([f32; 3], [f32; 2]);

/// Something that lies there, where the middle of its foot is in the same way, and its colour, as
/// sRGB.
pub(crate) type OnTop = (Prop, [u8; 3], [f32; 3]);

/// How likely anything lies on a part of a top.
const SHARE: f64 = 0.6;

/// What is eaten and played at tables.
const LAID: &[(Prop, [u8; 3])] = &[
    (Prop::BowlOfSalad, [150, 104, 62]),
    (Prop::PastaPotAndPlates, [176, 52, 44]),
    (Prop::BoardOfBreadAndCheese, [166, 124, 82]),
    (Prop::TeaForTwo, [92, 128, 156]),
    (Prop::BreakfastTray, [186, 148, 102]),
    (Prop::CandleAndWine, [120, 34, 44]),
    (Prop::BowlOfCereal, [92, 142, 176]),
    (Prop::VaseOfSunflowers, [72, 110, 142]),
    (Prop::FoldedNewspaper, [226, 222, 210]),
    (Prop::NotebookAndMug, [44, 92, 104]),
    (Prop::SmallSeaShellsDish, [222, 226, 224]),
    (Prop::SaltPepperAndNapkins, [236, 236, 234]),
    (Prop::CakeOnAStand, [225, 149, 170]),
    (Prop::BasketOfRolls, [197, 162, 111]),
    (Prop::PotOfMeltedCheese, [206, 97, 69]),
    (Prop::SushiOnABoard, [89, 89, 89]),
    (Prop::PotOfSoupWithALadle, [97, 144, 188]),
    (Prop::FlowersInALowBowl, [236, 236, 234]),
    (Prop::HalfEatenPizza, [212, 184, 149]),
    (Prop::HouseOfCards, [212, 63, 63]),
    (Prop::MagnifierAndStamps, [149, 63, 89]),
    (Prop::CoffeeToGoAndABun, [149, 108, 75]),
];
/// What lies on sideboards, chests of drawers and desks.
const LEFT: &[(Prop, [u8; 3])] = &[
    (Prop::NotebookAndMug, [150, 58, 48]),
    (Prop::PensInAPot, [66, 98, 120]),
    (Prop::PileOfPost, [232, 228, 216]),
    (Prop::BowlOfKeys, [186, 158, 120]),
    (Prop::FramedFamily, [124, 84, 52]),
    (Prop::ReadingGlassesOnBook, [62, 92, 78]),
    (Prop::VaseOfSunflowers, [206, 198, 184]),
    (Prop::SmallSeaShellsDish, [222, 226, 224]),
    (Prop::FoldedNewspaper, [226, 222, 210]),
    (Prop::FilesInATray, [89, 89, 97]),
    (Prop::CalendarOnADesk, [196, 69, 63]),
    (Prop::AddingMachine, [225, 223, 218]),
    (Prop::StaplerAndClips, [200, 63, 63]),
    (Prop::SmallFanOnADesk, [89, 162, 170]),
    (Prop::CoffeeToGoAndABun, [149, 108, 75]),
    (Prop::BowlOfSweets, [111, 162, 188]),
    (Prop::SmallPlantInAMug, [236, 188, 89]),
    (Prop::TowerOfFiles, [206, 177, 111]),
    (Prop::TelephoneWithACord, [203, 48, 48]),
    (Prop::CashBoxAndReceipts, [89, 144, 118]),
    (Prop::RemoteAndGlasses, [89, 89, 97]),
    (Prop::KnittingInABasket, [203, 173, 129]),
];

/// What lies on tables where people read.
const READ: &[(Prop, [u8; 3])] = &[
    (Prop::ReadingGlassesOnBook, [62, 92, 78]),
    (Prop::FoldedNewspaper, [226, 222, 210]),
    (Prop::PensInAPot, [66, 98, 120]),
    (Prop::ReadingGlassesOnBook, [132, 48, 44]),
    (Prop::SmallPlantInAMug, [236, 188, 89]),
    (Prop::CalendarOnADesk, [196, 69, 63]),
    (Prop::StaplerAndClips, [200, 63, 63]),
];

/// The free parts of the top of a piece and what may lie there.
fn spots(piece: Prop) -> (&'static [Spot], &'static [(Prop, [u8; 3])]) {
    match piece {
        Prop::DiningTable => (
            &[
                ([0.4, 0.75, 0.16], [0.5, 0.36]),
                ([-0.4, 0.75, 0.16], [0.5, 0.36]),
            ],
            LAID,
        ),
        Prop::RoundTable => (
            &[
                ([0.22, 0.755, 0.0], [0.3, 0.24]),
                ([-0.22, 0.755, 0.0], [0.3, 0.24]),
            ],
            LAID,
        ),
        Prop::GlassTable => (
            &[
                ([0.35, 0.755, 0.0], [0.52, 0.42]),
                ([-0.35, 0.755, 0.0], [0.52, 0.42]),
            ],
            LAID,
        ),
        Prop::BenchTable => (
            &[
                ([0.42, 0.753, 0.0], [0.38, 0.42]),
                ([-0.4, 0.753, 0.0], [0.38, 0.42]),
            ],
            LAID,
        ),
        Prop::TableForTwo => (
            &[
                ([0.18, 0.753, -0.19], [0.34, 0.25]),
                ([-0.18, 0.753, 0.19], [0.34, 0.25]),
            ],
            LAID,
        ),
        Prop::Sideboard => (&[([-0.1, 0.75, -0.07], [0.33, 0.24])], LEFT),
        Prop::ChestOfDrawers => (&[([0.0, 0.92, 0.0], [0.36, 0.4])], LEFT),
        Prop::WritingDesk => (&[([0.4, 0.755, -0.03], [0.3, 0.2])], LEFT),
        Prop::Workplace => (&[([0.59, 0.745, -0.09], [0.28, 0.24])], LEFT),
        Prop::BossDesk => (&[([-0.4, 0.785, -0.2], [0.5, 0.26])], LEFT),
        Prop::Reception => (&[([-0.7, 1.023, -0.2], [0.5, 0.2])], LEFT),
        _ => (&[], &[]),
    }
}

/// What lies on a piece of furniture, as `rng` draws it, to be put where the piece is.
pub(crate) fn on_top_of(piece: Prop, rng: &mut SeededRng) -> Vec<OnTop> {
    let (spots, things) = spots(piece);
    drawn(spots, things, rng)
}

/// What lies on a piece of furniture in a library, where nobody eats.
pub(crate) fn read_on_top_of(piece: Prop, rng: &mut SeededRng) -> Vec<OnTop> {
    drawn(spots(piece).0, READ, rng)
}

/// Some of `things` in `spots`.
fn drawn(spots: &[Spot], things: &[(Prop, [u8; 3])], rng: &mut SeededRng) -> Vec<OnTop> {
    let mut found: Vec<OnTop> = Vec::new();
    for (at, [wide, deep]) in spots {
        let (is_wanted, first) = (rng.chance(SHARE), rng.index(things.len()));
        let fits = things
            .iter()
            .cycle()
            .skip(first)
            .take(things.len())
            .find(|(thing, _)| {
                let size = thing.size_m();
                size.x <= *wide
                    && size.z <= *deep
                    && !found.iter().any(|(other, ..)| other == thing)
            });
        if let Some((thing, color)) = fits.filter(|_| is_wanted) {
            found.push((*thing, *color, *at));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::linear;

    const PIECES: [Prop; 11] = [
        Prop::DiningTable,
        Prop::RoundTable,
        Prop::GlassTable,
        Prop::BenchTable,
        Prop::TableForTwo,
        Prop::Sideboard,
        Prop::ChestOfDrawers,
        Prop::WritingDesk,
        Prop::Workplace,
        Prop::BossDesk,
        Prop::Reception,
    ];

    /// The highest of a model over a place on the floor, in metres.
    fn top_m(solid: &ow_props::Solid, (x, z): (f32, f32)) -> f32 {
        let mut top = 0.0_f32;
        for corners in solid.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|nth| solid.positions[corners[nth] as usize]);
            let all = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
            if all.abs() < 1e-9 {
                continue;
            }
            let of_a = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / all;
            let of_b = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / all;
            let of_c = 1.0 - of_a - of_b;
            if of_a >= 0.0 && of_b >= 0.0 && of_c >= 0.0 {
                top = top.max(of_a * a[1] + of_b * b[1] + of_c * c[1]);
            }
        }
        top
    }

    #[test]
    fn what_lies_on_a_top_lies_on_it_and_in_nothing_else_there() {
        for piece in PIECES {
            let solid = piece.solid(linear([200; 3], 1.0));
            let (free, things) = spots(piece);
            for (at, [wide, deep]) in free {
                let fit = |(thing, _): &&(Prop, [u8; 3])| {
                    thing.size_m().x <= *wide && thing.size_m().z <= *deep
                };
                assert!(things.iter().filter(fit).count() > 1, "{piece:?}");
                let mut on_it = 0;
                for across in -4..=4 {
                    for back in -4..=4 {
                        // A hair beside the seams of the model.
                        let x = at[0] + wide * 0.123 * across as f32 + 0.0011;
                        let z = at[2] + deep * 0.123 * back as f32 + 0.0013;
                        let off_m = top_m(&solid, (x, z)) - at[1];
                        assert!(off_m < 0.013, "{piece:?} {at:?}: {off_m} at {x}, {z}");
                        on_it += i32::from(off_m > -0.013);
                    }
                }
                // There are gaps between boards.
                assert!(on_it > 60, "{piece:?} {at:?}: {on_it}");
            }
        }
    }

    #[test]
    fn a_top_has_different_things_and_other_furniture_none() {
        let mut rng = SeededRng::new(8);
        let mut count = 0;
        for _ in 0..200 {
            let found = on_top_of(Prop::DiningTable, &mut rng);
            count += found.len();
            assert!(found.len() < 2 || found[0].0 != found[1].0);
        }
        assert!((180..300).contains(&count), "{count}");
        assert!(on_top_of(Prop::Couch, &mut rng).is_empty());
    }

    #[test]
    fn nobody_eats_in_a_library() {
        let mut rng = SeededRng::new(8);
        let all = (0..200).flat_map(|_| read_on_top_of(Prop::TableForTwo, &mut rng));
        let found: Vec<Prop> = all.map(|(thing, ..)| thing).collect();
        assert!((180..300).contains(&found.len()), "{}", found.len());
        assert!(
            found
                .iter()
                .all(|thing| READ.iter().any(|(read, _)| read == thing))
        );
    }
}
