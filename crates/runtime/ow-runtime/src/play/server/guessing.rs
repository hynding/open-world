//! What is asked at the guessing booth of a festival, and what lies there to guess from.
//!
//! Each festival asks for something else: the answer to a riddle among the lanterns, the name of
//! a flower at the blossom festival, how many balls are in a heap by the sea and how heavy a
//! pumpkin is at the harvest. The same number always gives the same question.

use crate::pier_stands::PartLook;
use ow_agents::Festival;
use ow_inventory::Catalogue;
use ow_math::{Quat, SeededRng, Vec3};
use ow_props::Prop;
use ow_session::PrimitiveShape;

/// How many answers there are to choose from.
pub(super) const ANSWERS: usize = 4;
/// Each riddle with its answer first and three that are wrong.
const RIDDLES: [(&str, [&str; ANSWERS]); 8] = [
    (
        "I am tall when I am young and short when I am old. What am I?",
        ["A candle", "A tree", "A shadow", "A kite"],
    ),
    (
        "The more you take, the more you leave behind. What are they?",
        ["Footsteps", "Coins", "Photos", "Cookies"],
    ),
    (
        "I have hands but cannot clap. What am I?",
        ["A clock", "A tree", "A glove", "A river"],
    ),
    (
        "I get wetter the more I dry. What am I?",
        ["A towel", "The sun", "A sponge", "An umbrella"],
    ),
    (
        "I have cities but no houses, and seas but no water. What am I?",
        ["A map", "A dream", "The moon", "A book"],
    ),
    (
        "I follow you all day and leave when it gets dark. What am I?",
        ["A shadow", "A dog", "The sun", "A kite"],
    ),
    (
        "I can fill a room and take up no space. What am I?",
        ["Light", "Water", "A chair", "Smoke"],
    ),
    (
        "I have many teeth and never bite. What am I?",
        ["A comb", "A shark", "A dog", "A clock"],
    ),
];
/// The flowers that are shown, by their names in the catalogue.
const FLOWERS: [&str; 7] = [
    "rose",
    "daisy",
    "lavender",
    "lily-of-the-nile",
    "bird-of-paradise",
    "poppy",
    "geranium",
];
/// What is asked about the flower and about the balls.
const WHICH_FLOWER: &str = "Which flower is this?";
const HOW_MANY: &str = "How many balls are in the heap?";

/// The top of the table that things lie on, behind the counter, and the middle of it, as the
/// booth is seen, in metres, with its size.
const TABLE_UP_M: f32 = 0.95;
const TABLE_AT_M: f32 = -1.5;
const TABLE_M: Vec3 = Vec3::new(2.0, TABLE_UP_M, 0.9);
const TABLE: [f32; 4] = [0.36, 0.2, 0.09, 1.0];
/// How many times as large as it grows a flower is shown, so that it is seen from the counter.
const FLOWER_TIMES: f32 = 2.2;
/// How wide a ball of the heap is, in metres, and how many there are at least and at most.
const BALL_M: f32 = 0.2;
const BALLS: (usize, usize) = (9, 20);
const BALLS_A_ROW: usize = 7;
/// How wide the small pumpkin is, in metres, how heavy it is, in kilograms, and how many times
/// as wide the large one is.
const SMALL_M: f32 = 0.24;
const SMALL_KG: f64 = 4.0;
const LARGE_TIMES: (f64, f64) = (1.5, 2.7);
/// The wrong answers, as shares of how heavy it is: one of these rows.
const WRONG_SHARES: [[f64; 3]; 3] = [[0.35, 0.6, 1.7], [0.6, 1.6, 2.4], [0.25, 0.45, 0.7]];

/// A question, its answers, and what it is about.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Question {
    pub(super) asks: String,
    pub(super) answers: [String; ANSWERS],
    /// Which answer is right.
    pub(super) right: usize,
    /// What lies there: the middle of each, as the booth is seen, in metres, and its look.
    pub(super) shows: Vec<(Vec3, PartLook)>,
}

fn thing(shape: PrimitiveShape, size: Vec3, color: [f32; 4]) -> PartLook {
    PartLook {
        shape,
        size,
        color,
        to_middle: Vec3::ZERO,
        turned: Quat::IDENTITY,
    }
}

/// The question of a number at a festival. `catalogue` has the names of flowers.
pub(super) fn question(festival: Festival, number: u64, catalogue: &Catalogue) -> Question {
    let mut rng = SeededRng::new(number).fork(u64::from(festival.number()));
    let mut shows = Vec::new();
    let table = Vec3::new(0.0, TABLE_UP_M * 0.5, TABLE_AT_M);
    shows.push((table, thing(PrimitiveShape::Cuboid, TABLE_M, TABLE)));
    // The right answer is the first of them until they are shuffled.
    let (asks, answers): (String, [String; ANSWERS]) = match festival {
        Festival::Lanterns => {
            let (asks, answers) = RIDDLES[rng.index(RIDDLES.len())];
            // The riddles hang from paper lanterns.
            for place in 0..5_u8 {
                let x = (f32::from(place) - 2.0) * 0.46;
                let up = TABLE_UP_M + 0.92 - 0.1 * f32::from(place % 2);
                let red = [0.62, 0.02, 0.02, 1.0];
                let paper = [0.85, 0.78, 0.6, 1.0];
                let round = Vec3::new(0.3, 0.27, 0.3);
                shows.push((
                    Vec3::new(x, up, TABLE_AT_M),
                    thing(PrimitiveShape::Sphere, round, red),
                ));
                shows.push((
                    Vec3::new(x, up - 0.27, TABLE_AT_M),
                    thing(PrimitiveShape::Cuboid, Vec3::new(0.1, 0.26, 0.004), paper),
                ));
            }
            (asks.to_owned(), answers.map(str::to_owned))
        }
        Festival::Blossom => {
            let first = rng.index(FLOWERS.len());
            let step = 1 + rng.index(FLOWERS.len() - 1);
            // Seven is a prime, so that no flower comes twice.
            let flowers: [&str; ANSWERS] =
                std::array::from_fn(|place| FLOWERS[(first + place * step) % FLOWERS.len()]);
            if let Some(look) = catalogue.get(flowers[0]).and_then(|item| item.look) {
                let size = Vec3::from_array(look.size_m) * FLOWER_TIMES;
                let [red, green, blue] = look.color;
                for x in [-0.28_f32, 0.0, 0.28] {
                    let up = TABLE_UP_M + size.y * 0.5;
                    shows.push((
                        Vec3::new(x, up, TABLE_AT_M),
                        thing(
                            PrimitiveShape::Prop(Prop::CutFlower),
                            size,
                            [red, green, blue, 1.0],
                        ),
                    ));
                }
            }
            let name = |item: &str| {
                let item = catalogue.get(item);
                item.map(|item| item.name.clone()).unwrap_or_default()
            };
            (WHICH_FLOWER.to_owned(), flowers.map(name))
        }
        Festival::Seaside => {
            let count = BALLS.0 + rng.index(BALLS.1 - BALLS.0 + 1);
            const DYES: [[f32; 4]; 4] = [
                [0.8, 0.08, 0.06, 1.0],
                [0.05, 0.25, 0.7, 1.0],
                [0.85, 0.6, 0.05, 1.0],
                [0.08, 0.5, 0.3, 1.0],
            ];
            // Each row lies on the one below, in the gaps between its balls and a little
            // farther back, so that every ball is seen.
            let (mut row, mut in_row, mut left) = (0_usize, BALLS_A_ROW, count);
            while left > 0 && in_row > 0 {
                let here = left.min(in_row);
                for place in 0..here {
                    let x = (place as f32 - (in_row as f32 - 1.0) * 0.5) * BALL_M * 1.02;
                    let up = TABLE_UP_M + BALL_M * (0.5 + 0.82 * row as f32);
                    let back = TABLE_AT_M + 0.2 - 0.06 * row as f32;
                    shows.push((
                        Vec3::new(x, up, back),
                        thing(
                            PrimitiveShape::Prop(Prop::BeachBall),
                            Vec3::splat(BALL_M),
                            DYES[rng.index(DYES.len())],
                        ),
                    ));
                }
                left -= here;
                row += 1;
                in_row -= 1;
            }
            let others: [usize; 3] = match rng.index(3) {
                0 => [count - 2, count + 1, count + 3],
                1 => [count - 3, count - 1, count + 2],
                _ => [count + 2, count + 4, count - 1],
            };
            let all = [count, others[0], others[1], others[2]];
            (
                HOW_MANY.to_owned(),
                all.map(|balls| format!("{balls} balls")),
            )
        }
        Festival::Harvest => {
            let times = rng.range(LARGE_TIMES.0, LARGE_TIMES.1);
            let weighs_kg = SMALL_KG * times.powi(3);
            let orange = [0.8, 0.27, 0.02, 1.0];
            let stem = [0.16, 0.2, 0.05, 1.0];
            for (x, wide_m) in [(-0.62_f32, SMALL_M), (0.25, SMALL_M * times as f32)] {
                let size = Vec3::new(wide_m, wide_m * 0.78, wide_m);
                let up = TABLE_UP_M + size.y * 0.5;
                let at = Vec3::new(x, up, TABLE_AT_M);
                // Two bodies across one another make its ribs.
                shows.push((at, thing(PrimitiveShape::Sphere, size, orange)));
                let narrow = Vec3::new(wide_m * 1.04, size.y * 0.97, wide_m * 0.62);
                for turn in 0..3_u8 {
                    let mut rib = thing(PrimitiveShape::Sphere, narrow, orange);
                    rib.turned = Quat::from_rotation_y(f32::from(turn) * 1.047);
                    shows.push((at, rib));
                }
                let top = at + Vec3::Y * (size.y * 0.5 + wide_m * 0.05);
                let stalk = Vec3::new(wide_m * 0.1, wide_m * 0.2, wide_m * 0.1);
                shows.push((top, thing(PrimitiveShape::Cuboid, stalk, stem)));
            }
            let shares = WRONG_SHARES[rng.index(WRONG_SHARES.len())];
            let all = [1.0, shares[0], shares[1], shares[2]];
            (
                format!("The small pumpkin weighs {SMALL_KG:.0} kg. How heavy is the large one?"),
                all.map(|share| format!("About {:.0} kilograms", weighs_kg * share)),
            )
        }
    };
    let right = rng.index(ANSWERS);
    let mut answers = answers;
    answers.swap(0, right);
    Question {
        asks,
        answers,
        right,
        shows,
    }
}

/// Every line that is said at a guessing booth, for the books of phrases.
#[cfg(test)]
pub(crate) fn everything_asked() -> Vec<String> {
    let mut lines: Vec<String> = [WHICH_FLOWER, HOW_MANY].map(str::to_owned).into();
    for (asks, answers) in RIDDLES {
        lines.push(asks.to_owned());
        lines.extend(answers.map(|answer| format!("1 {answer}")));
    }
    for festival in Festival::ALL {
        let question = question(festival, 3, &Catalogue::built_in());
        lines.push(question.asks);
        lines.extend(question.answers.map(|answer| format!("2 {answer}")));
    }
    lines.extend(
        [
            "One try costs $2.00",
            "That is right! Toy robot: yours",
            "That is right! Toy robot: too much to carry",
            "No, it was this: A candle",
            "You cannot pay for that",
        ]
        .map(str::to_owned),
    );
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_has_one_right_answer_and_it_is_there_to_be_seen() {
        let catalogue = Catalogue::built_in();
        for festival in Festival::ALL {
            let mut rights = [0; ANSWERS];
            for number in 0..200 {
                let asked = question(festival, number, &catalogue);
                assert_eq!(asked, question(festival, number, &catalogue));
                rights[asked.right] += 1;
                for (place, answer) in asked.answers.iter().enumerate() {
                    assert!(!answer.is_empty());
                    assert!(!asked.answers[..place].contains(answer), "{asked:?}");
                }
                // All of it stands within the booth and over the floor.
                for (at, look) in &asked.shows {
                    let half = look.size * 0.5;
                    assert!(at.x.abs() + half.x < 1.3, "{at:?} {look:?}");
                    assert!(at.y - half.y > -0.001 && at.y + half.y < 2.4, "{at:?}");
                    assert!((-2.6..-0.6).contains(&at.z));
                }
                if festival == Festival::Seaside {
                    let is_ball = |it: &&(Vec3, PartLook)| it.1.size == Vec3::splat(BALL_M);
                    let balls = asked.shows.iter().filter(is_ball).count();
                    assert_eq!(asked.answers[asked.right], format!("{balls} balls"));
                }
            }
            assert!(rights.iter().all(|count| *count > 20), "{rights:?}");
        }
    }
}
