//! Where someone was a moment ago.
//!
//! A player across a network is shown everyone a little in the past, and
//! what they do about it takes time to arrive. For what is over in a
//! moment, such as a push, the server judges by where people were on the
//! player's screen when the player acted.

use ow_geo::Geodetic;
use std::collections::VecDeque;

/// The furthest back the server looks, in ticks: half a second. A player
/// whose world is further behind than that is judged by the oldest place
/// kept, so that nobody can reach further back by saying so.
pub(super) const REWIND_TICKS: usize = 30;

/// The places of the last [`REWIND_TICKS`] ticks, oldest first.
#[derive(Debug, Clone, Default)]
pub(super) struct Trail {
    places: VecDeque<(u64, Geodetic)>,
}

impl Trail {
    /// Notes a place at a tick.
    pub(super) fn mark(&mut self, tick: u64, place: Geodetic) {
        while self.places.len() >= REWIND_TICKS {
            self.places.pop_front();
        }
        self.places.push_back((tick, place));
    }

    /// The place at a tick: the oldest kept for one further back, and
    /// `None` for tick 0, which stands for now, and for ticks to come.
    pub(super) fn at(&self, tick: u64) -> Option<Geodetic> {
        if tick == 0 {
            return None;
        }
        self.places
            .iter()
            .find(|(marked, _)| *marked >= tick)
            .map(|(_, place)| *place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trail_gives_the_place_at_a_tick_and_no_further_back_than_it_keeps() {
        let mut trail = Trail::default();
        for tick in 1..=100_u64 {
            trail.mark(tick, Geodetic::new(0.0, 0.0, tick as f64));
        }
        let height = |tick| trail.at(tick).map(|place| place.height_m);
        assert_eq!(height(90), Some(90.0));
        assert_eq!(height(100), Some(100.0));
        let oldest = 100.0 - REWIND_TICKS as f64 + 1.0;
        assert_eq!(height(3), Some(oldest));
        assert_eq!(height(0), None);
        assert_eq!(height(101), None);
    }
}
