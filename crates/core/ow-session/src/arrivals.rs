//! How unevenly messages arrive.
//!
//! What is sent at an even pace does not arrive at one: over most real
//! connections some messages take much longer than others. Whoever plays
//! them back evenly has to wait for the late ones, for as long as they are
//! usually late and no longer. [`Arrivals`] measures that.

use std::collections::VecDeque;

/// How long the soonest arrival is remembered at least, in seconds; at most
/// it is twice that. The way a connection takes changes, and clocks drift.
const SOONEST_KEPT_S: f64 = 2.0;
/// How many arrivals the usual lateness is judged by.
const JUDGED_BY: usize = 100;
/// The share of messages that are to be in time.
const IN_TIME: f64 = 0.96;

/// How late messages come that were sent at known moments.
///
/// The sender's clock and this end's need not agree on what time it is.
#[derive(Debug, Clone, Default)]
pub struct Arrivals {
    /// The least time from sending to arriving in this stretch and in the one
    /// before, by the two ends' clocks, in seconds.
    soonest: [Option<f64>; 2],
    /// When this stretch began, in seconds.
    since_s: f64,
    /// How much later than the soonest the last messages were, in seconds.
    late: VecDeque<f64>,
}

impl Arrivals {
    /// Takes note of a message that was sent at `sent_s` by the sender's clock
    /// and arrived at `at_s` by this end's.
    pub fn came(&mut self, at_s: f64, sent_s: f64) {
        let took_s = at_s - sent_s;
        if !took_s.is_finite() {
            return;
        }
        if at_s - self.since_s >= SOONEST_KEPT_S {
            self.soonest = [None, self.soonest[0]];
            self.since_s = at_s;
        }
        let least = self.soonest[0].map_or(took_s, |least| least.min(took_s));
        self.soonest[0] = Some(least);
        let least = self.soonest_s().unwrap_or(took_s);
        self.late.push_back(took_s - least);
        if self.late.len() > JUDGED_BY {
            self.late.pop_front();
        }
    }

    /// Forgets what the sender's clock said, but not how uneven the
    /// connection was: the sender has begun to count anew.
    pub fn begin_again(&mut self) {
        self.soonest = [None, None];
    }

    /// The least time from sending to arriving of late, by the two ends'
    /// clocks, in seconds. `None` before the first message.
    pub fn soonest_s(&self) -> Option<f64> {
        match self.soonest {
            [Some(now), Some(before)] => Some(now.min(before)),
            [now, before] => now.or(before),
        }
    }

    /// How much later than the soonest nearly all messages come at the most,
    /// in seconds.
    pub fn spread_s(&self) -> f64 {
        let mut late: Vec<f64> = self.late.iter().copied().collect();
        late.sort_by(f64::total_cmp);
        let place = (late.len() as f64 * IN_TIME) as usize;
        late.get(place.min(late.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::SeededRng;

    #[test]
    fn an_uneven_line_is_known_by_its_late_ones_and_a_few_stragglers_do_not_count() {
        let mut rng = SeededRng::new(9);
        let mut arrivals = Arrivals::default();
        assert_eq!((arrivals.soonest_s(), arrivals.spread_s()), (None, 0.0));
        for step in 0..400 {
            let sent_s = f64::from(step) * 0.05;
            let straggles = if step % 50 == 0 { 2.0 } else { 0.0 };
            // This end's clock is 1000 s ahead.
            let at_s = sent_s + 1_000.08 + rng.next_f64() * 0.1 + straggles;
            arrivals.came(at_s, sent_s);
        }
        let soonest_s = arrivals.soonest_s().unwrap();
        assert!((1_000.08..1_000.09).contains(&soonest_s), "{soonest_s}");
        assert!((0.08..0.11).contains(&arrivals.spread_s()));
    }

    #[test]
    fn a_line_that_grows_longer_is_noticed_within_seconds() {
        let mut arrivals = Arrivals::default();
        for step in 0..200 {
            let sent_s = f64::from(step) * 0.05;
            arrivals.came(sent_s + if step < 100 { 0.05 } else { 0.25 }, sent_s);
        }
        assert!((arrivals.soonest_s().unwrap() - 0.25).abs() < 1e-9);
        arrivals.begin_again();
        assert_eq!(arrivals.soonest_s(), None);
    }
}
