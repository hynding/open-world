//! What is told of a place: by guides to those they show round, by teachers and by books.
//!
//! The framework knows none of it. Whoever makes a world brings the lore of its places.

use crate::Identity;

/// What a teacher asks, and what a book says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizQuestion {
    /// The question.
    pub asks: String,
    /// What may be answered.
    pub answers: [String; 3],
    /// Which of them is right, from 0.
    pub right: usize,
    /// The same as a book tells it.
    pub fact: String,
}

impl QuizQuestion {
    /// A question, its three answers with the number of the right one, and the fact behind it.
    pub fn new(asks: &str, answers: [&str; 3], right: usize, fact: &str) -> Self {
        Self {
            asks: asks.to_owned(),
            answers: answers.map(str::to_owned),
            right,
            fact: fact.to_owned(),
        }
    }
}

/// What is told of a world. Empty for one that nobody has anything to tell of: its guides
/// keep silent, and its schools and libraries have nothing new.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Lore {
    /// What guides tell those they show round, a line at each halt.
    pub guide_lines: Vec<String>,
    /// What teachers ask, and books answer.
    pub questions: Vec<QuizQuestion>,
}

impl Lore {
    /// A little of what is true of most coasts, for tests and checks.
    pub fn sample() -> Self {
        let lines = [
            "Most afternoons the wind comes off the sea, because the land warms up faster.",
            "The tide comes in and goes out twice on most days.",
            "Sand is what is left of hills, brought down by streams.",
            "The waves here were made by winds far away.",
        ];
        Self {
            guide_lines: lines.map(str::to_owned).to_vec(),
            questions: vec![QuizQuestion::new(
                "What pulls the tide up and down?",
                ["The wind", "The moon", "The rivers"],
                1,
                "The moon pulls the tide up and down, and the sun helps a little.",
            )],
        }
    }

    /// What a guide tells those they show round, by the number of the guide and how many times
    /// they have stood, in the order of the lines. `None` when there is nothing to tell.
    pub fn guide_line(&self, guide: &Identity, halts: u32) -> Option<&str> {
        let count = self.guide_lines.len();
        // So many steps at a time that every line comes once before any comes again.
        let step = [5, 7, 11, 13]
            .into_iter()
            .find(|step| !count.is_multiple_of(*step))
            .unwrap_or(1);
        let begins = (guide.seed >> 9) as usize;
        let number = (begins + halts as usize * step).checked_rem(count)?;
        self.guide_lines.get(number).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;
    use std::collections::BTreeSet;

    #[test]
    fn a_guide_tells_everything_before_anything_again() {
        for count in [1, 4, 5, 10, 12, 35] {
            let lore = Lore {
                guide_lines: (0..count).map(|line| line.to_string()).collect(),
                ..Lore::default()
            };
            let guide = identity(7);
            let told: BTreeSet<&str> = (0..count)
                .filter_map(|halt| lore.guide_line(&guide, halt))
                .collect();
            assert_eq!(told.len(), count as usize);
        }
    }

    #[test]
    fn nothing_is_told_of_a_world_without_lore() {
        assert_eq!(Lore::default().guide_line(&identity(7), 3), None);
    }

    #[test]
    fn the_sample_knows_its_answers() {
        for question in Lore::sample().questions {
            let right = question.answers.get(question.right).unwrap();
            assert!(question.fact.contains(right.as_str()), "{question:?}");
        }
    }
}
