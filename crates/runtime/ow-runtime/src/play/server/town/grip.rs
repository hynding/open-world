//! Taking hold of someone, and nets.
//!
//! A player who holds their guard up and presses the push control takes hold
//! of whoever stands just in front. Whoever is held goes where the player
//! turns and walks, and struggles: the bolder they are the sooner they are
//! free. The push control throws them down, and letting the guard go lets
//! them go. A net holds someone where they stand in the same way. Nobody is
//! hurt by being held.

use super::{Person, Town, apart, given, offset};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::{Composure, Deed};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::Transform;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// How far in front of a player whoever they hold is kept, in metres.
const HELD_AHEAD_M: f64 = 0.62;
/// How long a player is told what they did, in seconds.
const TOLD_FOR_S: f64 = 4.0;

impl Person {
    /// How long somebody or something that holds someone of middling
    /// boldness for `seconds` holds them.
    fn held_for_s(&self, seconds: f64) -> f64 {
        seconds.max(0.0) * (1.5 - self.identity.traits.boldness.clamp(0.0, 1.0))
    }
}

impl Town {
    /// Has someone held where they are, for `seconds` if they are of
    /// middling boldness. Returns whether they are.
    pub(super) fn hold(&mut self, index: usize, seconds: f64) -> bool {
        let rules = self.conflict;
        let Some(person) = self.people.get_mut(index) else {
            return false;
        };
        // Whoever wears handcuffs is held already, and for longer.
        if person.is_cuffed {
            return false;
        }
        let seconds = person.held_for_s(seconds);
        if !person.composure.hold(seconds, &rules) {
            return false;
        }
        person.crossing = None;
        person.at_stop = None;
        person.foe = None;
        person.fighter.bout.call_off();
        true
    }

    /// Where someone held is, while they are.
    fn held(&self, id: u64) -> Option<&Person> {
        self.people
            .iter()
            .find(|person| person.id == id && person.composure.is_held())
    }
}

impl PlayServer {
    /// The push control with a guard up: takes hold of whoever stands just
    /// in front, as things stood at the tick `seen`. Returns whether the
    /// press was used up.
    pub(in crate::play::server) fn take_hold(
        &mut self,
        peer: PeerId,
        seen: u64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self
            .players
            .get(&peer)
            .filter(|player| Self::has_hands_free(player))
        else {
            return false;
        };
        if self.safety.covers(player.place) {
            return false;
        }
        let facing_rad = player.character.facing_rad;
        let Some(index) = self
            .town
            .in_front(player.place, facing_rad, seen)
            .filter(|index| {
                // Not out of the hands of somebody else.
                let id = self.town.people.get(*index).map(|person| person.id);
                !self.players.values().any(|other| other.holds == id)
            })
        else {
            return false;
        };
        let strength = player.fighter.injuries.strength(&self.town.strike);
        let seconds = self.town.conflict.hold_seconds * strength;
        if !self.town.hold(index, seconds) {
            return false;
        }
        let Some(person) = self.town.people.get(index) else {
            return false;
        };
        let (id, name, at) = (person.id, given(&person.identity).to_owned(), person.place);
        self.note_deed(peer, id, Deed::Held);
        let within_m = self.town.conflict.push_seen_within_m;
        self.town.frighten(at, within_m);
        let follows = self.offend_by(peer, id, ow_agents::Offence::Push, context);
        let now = context.clock.simulated_seconds();
        if let Some(player) = self.players.get_mut(&peer) {
            player.holds = Some(id);
            player.keeps_hold = true;
            player.fighter.bout.call_off();
            player.said = Some((
                format!(
                    "You have hold of {name}. Q throws them down; let X go to let them go.{follows}"
                ),
                now + TOLD_FOR_S,
            ));
        }
        self.equipment.watch.taken_hold += 1;
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player took hold of someone");
        true
    }

    /// One tick of the people players have hold of: they go where they are
    /// taken, until they are let go or struggle free.
    pub(super) fn step_grips(&mut self, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        for (peer, player) in &mut self.players {
            let Some(id) = player.holds else {
                continue;
            };
            let keeps = Self::has_hands_free(player) && player.keeps_hold;
            let facing_rad = player.character.facing_rad;
            let place = player.place;
            let Some(person) = self
                .town
                .people
                .iter_mut()
                .find(|person| person.id == id && !person.composure.is_down())
            else {
                player.holds = None;
                continue;
            };
            if keeps && person.composure.is_held() {
                person.place = taken_to(place, facing_rad, |at| {
                    self.ground
                        .surface_m(at.latitude_rad, at.longitude_rad, place.height_m)
                });
                person.heading_rad = facing_rad;
                if let Some(transform) = context.world.get_mut::<Transform>(person.entity) {
                    *transform = Self::person_transform(person.place, facing_rad);
                }
                continue;
            }
            player.holds = None;
            let name = given(&person.identity);
            let said = if person.composure.is_held() {
                person.composure = Composure::Returning;
                format!("You let {name} go.")
            } else {
                self.equipment.watch.struggled_free += 1;
                // Someone bold has had enough of it.
                if person.is_bold(&self.town.strike) && self.town.strike.enabled >= 0.5 {
                    person.composure = Composure::Fighting {
                        left_s: self.town.strike.cools_after_s.max(0.0),
                    };
                    person.foe = Some(*peer);
                }
                format!("{name} got free of you.")
            };
            player.said = Some((said, now + TOLD_FOR_S));
        }
    }

    /// Where whoever a player has hold of is.
    pub fn held_by(&self, peer: PeerId) -> Option<Geodetic> {
        let id = self.players.get(&peer)?.holds?;
        self.town.held(id).map(|person| person.place)
    }
}

/// Where someone held by a player at `place` is kept.
fn taken_to(
    place: Geodetic,
    facing_rad: f64,
    ground_m: impl Fn(Geodetic) -> Option<f64>,
) -> Geodetic {
    let (east, north) = facing_rad.sin_cos();
    let mut at = offset(
        &LocalFrame::at(place),
        east * HELD_AHEAD_M,
        north * HELD_AHEAD_M,
        place.height_m,
    );
    // On the ground there, unless that is another storey.
    if let Some(ground_m) = ground_m(at)
        && (ground_m - place.height_m).abs() < 1.0
    {
        at.height_m = ground_m;
    }
    debug_assert!(apart(place, at).0 < 1.0);
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_held_is_kept_just_ahead_and_on_the_ground() {
        let place = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let at = taken_to(place, std::f64::consts::FRAC_PI_2, |_| Some(10.2));
        let local = LocalFrame::at(place).to_local(at.to_ecef());
        assert!((local.x - HELD_AHEAD_M).abs() < 1e-3 && local.z.abs() < 1e-3);
        assert_eq!(at.height_m, 10.2);
        assert_eq!(taken_to(place, 0.0, |_| Some(4.0)).height_m, 10.0);
    }
}
