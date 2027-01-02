//! The last few things somebody has had to do with, so that they do not turn to them again at
//! once.

/// How many of them there are.
const KEPT: usize = 12;

/// The numbers of the last few.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Lately {
    numbers: [Option<u64>; KEPT],
    next: usize,
}

impl Lately {
    /// Whether the thing of a number is one of them.
    pub(super) fn has(&self, number: u64) -> bool {
        self.numbers.contains(&Some(number))
    }

    /// Notes the thing of a number, in the place of the one longest ago.
    pub(super) fn note(&mut self, number: u64) {
        if self.has(number) {
            return;
        }
        if let Some(place) = self.numbers.get_mut(self.next) {
            *place = Some(number);
        }
        self.next = (self.next + 1) % KEPT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_long_ago_is_new_again() {
        let mut lately = Lately::default();
        assert!(!lately.has(0));
        for number in 0..=KEPT as u64 {
            lately.note(number);
            lately.note(number);
        }
        assert!(!lately.has(0) && lately.has(1) && lately.has(KEPT as u64));
    }
}
