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
    /// Whether the same goes on round all of them, as it mostly does.
    is_same: bool,
    /// What goes on where nobody is.
    otherwise: Turn,
}

impl StreetTurns {
    fn of(each: Vec<(DVec3, Turn)>, otherwise: Turn) -> Self {
        let first = each.first().map(|(_, turn)| *turn);
        Self {
            is_same: each.iter().all(|(_, turn)| Some(*turn) == first),
            each,
            otherwise,
        }
    }

    /// What goes on at a place, in Earth-centred metres.
    pub(super) fn at(&self, place: DVec3) -> &Turn {
        let Some((_, first)) = self.each.first() else {
            return &self.otherwise;
        };
        if self.is_same {
            return first;
        }
        let (mut nearest, mut least) = (first, f64::INFINITY);
        for (at, turn) in &self.each {
            let away = (*at - place).length_squared();
            if away < least {
                (nearest, least) = (turn, away);
            }
        }
        nearest
    }

    /// What goes on round each, or what would if anybody were there: nothing is over because
    /// nobody has come yet.
    fn all(&self) -> impl Iterator<Item = &Turn> {
        let otherwise = self.each.is_empty().then_some(&self.otherwise);
        self.each.iter().map(|(_, turn)| turn).chain(otherwise)
    }

    /// How many the weather lets out where it lets out most, from 0 to 1.
    pub(super) fn most_outdoors(&self) -> f64 {
        self.all().map(|turn| turn.outdoors).fold(0.0, f64::max)
    }

    /// Whether something is so of what goes on round anybody.
    pub(super) fn any(&self, is_so: impl Fn(&Turn) -> bool) -> bool {
        self.all().any(is_so)
    }

    /// The first there is round anybody of something.
    pub(super) fn find<T>(&self, of: impl Fn(&Turn) -> Option<T>) -> Option<T> {
        self.all().find_map(of)
    }
}

impl PlayServer {
    /// What goes on round each player after so many seconds of play.
    pub(super) fn street_turns(&self, simulated_seconds: f64) -> StreetTurns {
        let skies = self.skies();
        let outdoors = |at: DVec3| skies.at(at).outdoor_share();
        let each = self.watchers().into_iter().map(|at| {
            let turn = self.street_turn(simulated_seconds, outdoors(at));
            (at, turn)
        });
        let otherwise = self.street_turn(simulated_seconds, self.weather.outdoor_share());
        StreetTurns::of(each.collect(), otherwise)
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
        let turns = StreetTurns::of(vec![(DVec3::ZERO, wet), (east, fair)], wet);
        assert!(!turns.at(DVec3::new(300.0, 0.0, 0.0)).has_market);
        assert!(turns.at(DVec3::new(3_700.0, 0.0, 0.0)).has_market);
        assert!(turns.any(|turn| turn.has_market));
        assert_eq!(turns.find(|turn| turn.yard_sales), None);
        let unseen = StreetTurns::of(Vec::new(), fair);
        assert!(unseen.any(|turn| turn.has_market));
    }
}
