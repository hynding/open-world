//! Places where nobody can be harmed.
//!
//! Whoever is in one keeps the health and the limbs they have, whatever befalls them there. Who
//! stands in one strikes, pushes and holds nobody, nobody in it is struck or held from outside,
//! and nothing that drives through it knocks anybody down.

use super::PlayServer;
use super::town::apart_within;
use crate::{SafeHere, ServerContext};
use ow_bodies::Injuries;
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use std::collections::BTreeMap;

/// How long a player is told so, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// What somebody is told who would harm another there.
const NOT_HERE: &str = "Nobody can be harmed here.";

/// Where nobody can be harmed, and how those there are.
#[derive(Debug, Default)]
pub(super) struct Safety {
    /// Whether that is the whole world.
    is_everywhere: bool,
    /// The middle of each place, how far it reaches in metres, and its name.
    places: Vec<(Geodetic, f64, String)>,
    /// Which place each player is in, for those who are in one.
    within: BTreeMap<PeerId, String>,
    /// How those who are in one were before this tick.
    before: BTreeMap<PeerId, (f64, Injuries)>,
}

impl Safety {
    /// Whether nobody at a place can be harmed.
    pub(super) fn covers(&self, at: Geodetic) -> bool {
        self.is_everywhere || self.place_at(at).is_some()
    }

    fn place_at(&self, at: Geodetic) -> Option<&str> {
        let mut places = self.places.iter();
        places
            .find(|(middle, within_m, _)| apart_within(at, *middle, *within_m).is_some())
            .map(|(.., name)| name.as_str())
    }

    /// Whether it makes no difference to anybody.
    pub(super) fn is_nowhere(&self) -> bool {
        !self.is_everywhere && self.places.is_empty()
    }
}

impl PlayServer {
    /// Notes where nobody can be harmed in this tick, how those there are, and tells those who
    /// come and go.
    pub(super) fn note_safety(&mut self, context: &mut ServerContext<'_>) {
        let here = context.world.resource::<SafeHere>();
        let places = here.into_iter().flat_map(|here| here.0.iter());
        self.safety.places.clear();
        self.safety.places.extend(places.map(|place| {
            let middle = Geodetic::from_degrees(place.latitude_deg, place.longitude_deg, 0.0);
            (middle, place.within_m, place.name.clone())
        }));
        let practising = (self.players.values()).filter_map(|player| player.practice.as_deref());
        self.safety
            .places
            .extend(practising.map(super::practice::Practice::area));
        self.safety.is_everywhere = self.lobby_rules.safe_everywhere >= 0.5;
        self.safety.before.clear();
        if self.safety.is_nowhere() && self.safety.within.is_empty() {
            return;
        }
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for (peer, player) in &mut self.players {
            let practises = player
                .practice
                .as_deref()
                .map(super::practice::Practice::title);
            if practises.is_some() || self.safety.covers(player.place) {
                let as_is = (player.character.health, player.fighter.injuries);
                self.safety.before.insert(*peer, as_is);
            }
            // Whoever practises is safe as far as they may go.
            let now = practises.or_else(|| self.safety.place_at(player.place));
            let was = self.safety.within.get(peer).map(String::as_str);
            if now == was || !player.world_known {
                continue;
            }
            player.said = match (now, was) {
                (Some(now), _) => Some((format!("Nobody can be harmed here: {now}"), until_s)),
                (None, Some(was)) => Some((
                    format!("You leave {was}, where nobody can be harmed"),
                    until_s,
                )),
                (None, None) => None,
            };
            let now = now.map(str::to_owned);
            match now {
                Some(now) => self.safety.within.insert(*peer, now),
                None => self.safety.within.remove(peer),
            };
        }
        let players = &self.players;
        self.safety
            .within
            .retain(|peer, _| players.contains_key(peer));
    }

    /// Has a player who is given another health and other limbs keep those, also where nobody
    /// can be harmed.
    pub(super) fn is_as_given(&mut self, peer: ow_port_net::PeerId) {
        self.safety.before.remove(&peer);
    }

    /// Gives those who are where nobody can be harmed what they have lost in this tick.
    pub(super) fn undo_harm(&mut self) {
        for (peer, (health, injuries)) in &self.safety.before {
            let Some(player) = self.players.get_mut(peer) else {
                continue;
            };
            player.character.health = player.character.health.max(*health);
            let now = &mut player.fighter.injuries;
            if ow_bodies::Region::ALL
                .iter()
                .any(|region| now.of(*region) > injuries.of(*region))
            {
                *now = *injuries;
            }
        }
    }

    /// Whether a player is where they can harm nobody. They are told so.
    pub(super) fn is_kept_from_harming(&mut self, peer: PeerId, seconds: f64) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let is_safe = self.safety.covers(player.place);
        if is_safe {
            player.said = Some((NOT_HERE.to_owned(), seconds + TOLD_FOR_S));
        }
        is_safe
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_reaches_as_far_as_it_says_at_any_height() {
        let middle = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let safety = Safety {
            places: vec![(middle, 50.0, "Yard".to_owned())],
            ..Safety::default()
        };
        // A thousandth of a degree of latitude is 111 m.
        let north = |degrees: f64, up_m| Geodetic::from_degrees(34.0 + degrees, -118.5, up_m);
        assert!(safety.covers(north(0.0004, 90.0)));
        assert!(!safety.covers(north(0.0005, 0.0)));
        assert!(!Safety::default().covers(middle));
        let everywhere = Safety {
            is_everywhere: true,
            ..Safety::default()
        };
        assert!(everywhere.covers(north(1.0, 0.0)) && !everywhere.is_nowhere());
    }
}
