//! What has been taken today from places that have more another day: flowers, oranges, what is
//! in drawers and what was washed up in the drains.

use ow_session::{KeptTaken, MAX_KEPT_TAKEN, TakenPlace};
use std::collections::BTreeMap;

/// What was taken, by everybody in the world together.
#[derive(Debug, Default)]
pub(super) struct Takings {
    /// By place: the last day something was, counted from 1970, and how many that day.
    by: BTreeMap<TakenPlace, (i64, u32)>,
}

impl Takings {
    /// What a saved game knows of.
    pub(super) fn of(kept: Vec<KeptTaken>) -> Self {
        let by = kept
            .into_iter()
            .map(|one| (one.place, (one.day, one.count)));
        Self { by: by.collect() }
    }

    /// How many were taken from a place on a day, counted from 1970.
    pub(super) fn on(&self, place: TakenPlace, day: i64) -> u32 {
        match self.by.get(&place) {
            Some((last, count)) if *last == day => *count,
            _ => 0,
        }
    }

    /// One more is taken from a place on a day.
    pub(super) fn take(&mut self, place: TakenPlace, day: i64) {
        let count = self.on(place, day).saturating_add(1);
        self.by.insert(place, (day, count));
    }

    /// What is worth keeping on a day, the newest first: what was taken before the day before
    /// it has grown again wherever on the earth it is.
    pub(super) fn kept(&self, today: i64) -> Vec<KeptTaken> {
        let all = self.by.iter().map(|(place, (day, count))| KeptTaken {
            place: *place,
            day: *day,
            count: *count,
        });
        let mut kept: Vec<KeptTaken> = all.filter(|one| one.day >= today - 1).collect();
        kept.sort_by_key(|one| std::cmp::Reverse(one.day));
        kept.truncate(MAX_KEPT_TAKEN);
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::TakenFrom;

    #[test]
    fn what_was_taken_is_back_another_day_and_then_not_kept() {
        let place = |number| TakenPlace {
            from: TakenFrom::Drawer,
            within: 7,
            number,
        };
        let mut takings = Takings::default();
        takings.take(place(0), 10);
        takings.take(place(0), 10);
        takings.take(place(1), 12);
        assert_eq!((takings.on(place(0), 10), takings.on(place(0), 11)), (2, 0));
        let again = Takings::of(takings.kept(12));
        assert_eq!((again.on(place(0), 10), again.on(place(1), 12)), (0, 1));
        assert_eq!(Takings::of(takings.kept(11)).on(place(0), 10), 2);
    }
}
