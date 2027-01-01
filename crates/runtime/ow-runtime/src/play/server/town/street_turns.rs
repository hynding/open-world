//! What goes on in the streets round each player.
//!
//! Rain, heat and wind reach one place before another, so that there may be a market round one
//! player while it pours round another. Each thing asks for the turn of whoever is nearest to
//! where it is.

use super::buskers::Turn;
use crate::play::server::PlayServer;
use ow_math::DVec3;

/// What goes on round everyone things are put out for.
pub(super) struct StreetTurns {
    /// Where each is, in Earth-centred metres, and what goes on there.
    each: Vec<(DVec3, Turn)>,
    /// What goes on where nobody is.
    otherwise: Turn,
}

impl StreetTurns {
    /// What goes on at a place, in Earth-centred metres.
    pub(super) fn at(&self, place: DVec3) -> &Turn {
        // Mostly it is the same for all.
        let Some((_, first)) = self.each.first() else {
            return &self.otherwise;
        };
        if self.each.iter().all(|(_, turn)| turn == first) {
            return first;
        }
        let away_m = |at: &DVec3| at.distance(place);
        (self.each.iter())
            .min_by(|(a, _), (b, _)| away_m(a).total_cmp(&away_m(b)))
            .map_or(first, |(_, turn)| turn)
    }

    /// Whether something is so of what goes on round anybody.
    pub(super) fn any(&self, is_so: impl Fn(&Turn) -> bool) -> bool {
        self.each.iter().any(|(_, turn)| is_so(turn))
    }

    /// The first there is round anybody of something.
    pub(super) fn find<T>(&self, of: impl Fn(&Turn) -> Option<T>) -> Option<T> {
        self.each.iter().find_map(|(_, turn)| of(turn))
    }
}

impl PlayServer {
    /// What goes on round each player after so many seconds of play.
    pub(super) fn street_turns(&self, simulated_seconds: f64) -> StreetTurns {
        let outdoors = |at: DVec3| self.weather_near(at).outdoor_share();
        let each = self.watchers().into_iter().map(|at| {
            let turn = self.street_turn(simulated_seconds, outdoors(at));
            (at, turn)
        });
        StreetTurns {
            each: each.collect(),
            otherwise: self.street_turn(simulated_seconds, self.weather.outdoor_share()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_by_whoever_is_nearest() {
        let wet = Turn::default();
        let fair = Turn {
            has_market: true,
            ..Turn::default()
        };
        let east = DVec3::new(4_000.0, 0.0, 0.0);
        let turns = StreetTurns {
            each: vec![(DVec3::ZERO, wet), (east, fair)],
            otherwise: wet,
        };
        assert!(!turns.at(DVec3::new(300.0, 0.0, 0.0)).has_market);
        assert!(turns.at(DVec3::new(3_700.0, 0.0, 0.0)).has_market);
        assert!(turns.any(|turn| turn.has_market));
        assert_eq!(turns.find(|turn| turn.yard_sales), None);
    }
}
