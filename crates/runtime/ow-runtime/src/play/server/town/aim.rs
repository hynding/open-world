//! What something thrown or fired does to whoever it hits.
//!
//! A ball smarts where it lands and paint marks; either is answered as a
//! blow is. A net holds someone where they stand until they work free of
//! it, and hurts nobody. Harmful shots reach other players only if the
//! strike rules let players hurt each other; paint always does.

use super::brawl::{Blow, Dealt, Hit};
use super::{Person, apart, given};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_agents::Deed;
use ow_bodies::Region;
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_flight::hits_person;
use ow_geo::LocalFrame;
use ow_inventory::Strike;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId, Replicated};
use ow_sound::NoiseKind;

/// Above this share of someone's height it is their head that is hit.
const HEAD_ABOVE: f64 = 0.86;
/// Above this share of someone's height, and below the head, it is their
/// chest or an arm; below it a leg.
const TORSO_ABOVE: f64 = 0.47;
/// Nobody farther off than this is looked at along a shot, in metres.
const LOOKS_WITHIN_M: f64 = 400.0;
/// The attention being painted draws, as a share of a blow's.
const PAINT_HEAT: f64 = 0.5;
/// How long a player is told what a shot did, in seconds.
const TOLD_FOR_S: f64 = 4.0;

/// Whom a shot has hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum Target {
    /// Someone on the street, by their place in the town's list.
    Person(usize),
    /// Another player.
    Player(PeerId),
}

/// A shot that has reached someone.
pub(in crate::play::server) struct Arrival {
    pub(in crate::play::server) target: Target,
    /// How high up them it hit, as a share of their height.
    pub(in crate::play::server) up_share: f64,
    /// The compass direction it was going, in radians.
    pub(in crate::play::server) heading_rad: f64,
    pub(in crate::play::server) strike: Strike,
    /// The colour it leaves, if it is paint.
    pub(in crate::play::server) color: [f32; 4],
}

/// Which region is hit at a share of someone's height.
fn region_at(up_share: f64) -> Region {
    if up_share > HEAD_ABOVE {
        Region::Head
    } else if up_share > TORSO_ABOVE {
        Region::Torso
    } else {
        Region::Legs
    }
}

impl Person {
    /// Paints them, or takes the paint off again. Returns the colour they
    /// were, or `None` while they are not drawn as a figure.
    fn recolor(entity: Entity, to: [f32; 4], world: &mut World) -> Option<[f32; 4]> {
        match world.get_mut::<Appearance>(entity) {
            Some(Appearance::Figure { color, .. }) => Some(std::mem::replace(color, to)),
            _ => None,
        }
    }
}

impl PlayServer {
    /// Whom a shot of `shooter` meets first on its way from `from` to `to`
    /// in `frame`, how far along that is as a share of the way, and how high
    /// up them.
    pub(in crate::play::server) fn shot_meets(
        &self,
        shooter: PeerId,
        frame: &LocalFrame,
        (from, to): (DVec3, DVec3),
        strike: Strike,
    ) -> Option<(f64, Target, f64)> {
        let (tall_m, radius_m) = (self.character_rules.height_m, self.character_rules.radius_m);
        let meets = |place: ow_geo::Geodetic, height_m: f64| {
            let feet = frame.to_local(place.to_ecef());
            if (feet - from).length() > LOOKS_WITHIN_M {
                return None;
            }
            hits_person(from, to, feet, height_m, radius_m)
        };
        let people = self
            .town
            .people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.composure.can_be_knocked())
            .filter_map(|(index, person)| {
                let (share, up) = meets(person.place, tall_m)?;
                Some((share, Target::Person(index), up))
            });
        let hurts = self.town.strike.enabled >= 0.5 && self.town.strike.players >= 0.5;
        let harmless = matches!(strike, Strike::Paint);
        let players = self
            .players
            .iter()
            .filter(|(peer, player)| {
                **peer != shooter
                    && (harmless || (hurts && matches!(strike, Strike::Smart { .. })))
                    && Self::can_be_hit(player)
            })
            .filter_map(|(peer, player)| {
                // What goes over somebody who keeps low does not hit them.
                let shows_m = player.character.shows_up_to_m(&self.character_rules);
                let (share, up) = meets(player.place, shows_m)?;
                Some((share, Target::Player(*peer), up))
            });
        people.chain(players).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Whether a player stands where something can hit them.
    fn can_be_hit(player: &Player) -> bool {
        player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.world_known
            && player.character.mode != Mode::Swimming
            && player.character.is_alive()
            && !player.composure.is_down()
    }

    /// Whoever a shot has reached takes it. Returns whom it holds, if it is
    /// a net that has caught someone: their number, their figure and what
    /// clients know them by.
    pub(in crate::play::server) fn shot_lands(
        &mut self,
        shooter: PeerId,
        arrival: &Arrival,
        context: &mut ServerContext<'_>,
    ) -> Option<(u64, Entity, NetId)> {
        match arrival.target {
            Target::Player(peer) => {
                self.player_is_hit(peer, arrival, context);
                None
            }
            Target::Person(index) => self.person_is_hit(shooter, index, arrival, context),
        }
    }

    fn player_is_hit(&mut self, peer: PeerId, arrival: &Arrival, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        match arrival.strike {
            Strike::Paint => {
                let paint_s = self.equipment.rules.paint_s.max(0.0);
                if let Some(player) = self.players.get_mut(&peer) {
                    player.painted = Some((arrival.color, now + paint_s));
                    player.said = Some(("You have been painted.".to_owned(), now + TOLD_FOR_S));
                    self.equipment.watch.painted += 1;
                }
            }
            Strike::Smart { harm_times } => {
                let Some(place) = self.players.get(&peer).map(|player| player.place) else {
                    return;
                };
                let rules = ow_bodies::StrikeRules {
                    harm: self.town.strike.harm * harm_times * self.equipment.rules.harm_times,
                    ..self.town.strike
                };
                let (east, north) = arrival.heading_rad.sin_cos();
                let blow = Blow {
                    from: super::offset(&LocalFrame::at(place), -east, -north, place.height_m),
                    heading_rad: arrival.heading_rad,
                    low: arrival.up_share <= TORSO_ABOVE,
                    strength: 1.0,
                    roll: self.blow_roll(),
                };
                self.strike_player(peer, &blow, "Something thrown", &rules, context);
            }
            Strike::Hold { .. } | Strike::Sting { .. } => {}
        }
    }

    fn person_is_hit(
        &mut self,
        shooter: PeerId,
        index: usize,
        arrival: &Arrival,
        context: &mut ServerContext<'_>,
    ) -> Option<(u64, Entity, NetId)> {
        let now = context.clock.simulated_seconds();
        let strikes = self.town.strike.enabled >= 0.5;
        let shot = self.equipment.rules;
        let mut hit = Hit {
            region: region_at(arrival.up_share),
            share: 0.0,
            blocked: false,
        };
        let at = self.town.people.get(index)?.place;
        if self.safety.covers(at) || self.is_kept_from_harming(shooter, now) {
            return None;
        }
        let is_attacked = (self.town.people.get(index))
            .is_some_and(|person| self.calming.has_come_at(shooter, person.id, now));
        let person = self.town.people.get_mut(index)?;
        let (id, entity) = (person.id, person.entity);
        let mut dealt = Dealt {
            heading_rad: arrival.heading_rad,
            times: 1.0,
            did: "hit",
        };
        match arrival.strike {
            Strike::Smart { harm_times } => {
                if strikes {
                    hit.share = self.town.strike.harm * harm_times * shot.harm_times.max(0.0);
                    person.fighter.injuries.harm(hit.region, hit.share);
                    self.equipment.watch.hits += 1;
                    self.noise
                        .make(NoiseKind::Ball, person.place.to_ecef(), 0.0);
                    self.person_answers(shooter, index, &hit, &dealt, context);
                }
                None
            }
            Strike::Paint => {
                let was = Person::recolor(entity, arrival.color, context.world)?;
                self.equipment
                    .paint(entity, was, now + shot.paint_s.max(0.0));
                self.equipment.watch.painted += 1;
                if strikes {
                    dealt.did = "painted";
                    dealt.times *= PAINT_HEAT;
                    self.person_answers(shooter, index, &hit, &dealt, context);
                }
                None
            }
            Strike::Hold { seconds } | Strike::Sting { seconds } => {
                let stings = matches!(arrival.strike, Strike::Sting { .. });
                let (name, at) = (given(&person.identity).to_owned(), person.place);
                if !self.town.hold(index, seconds) {
                    return None;
                }
                self.note_deed(shooter, id, Deed::Held);
                let watch = &mut self.equipment.watch;
                watch.netted += u32::from(!stings);
                watch.stung += u32::from(stings);
                self.town
                    .frighten(at, self.town.conflict.push_seen_within_m);
                // Whoever is come at may hold them back.
                let follows = if is_attacked {
                    ""
                } else {
                    self.offend_by(shooter, id, ow_agents::Offence::Push, context)
                };
                if let Some(player) = self.players.get_mut(&shooter) {
                    let what = if stings {
                        format!("{name} rubs their eyes.")
                    } else {
                        format!("The net has caught {name}.")
                    };
                    player.said = Some((format!("{what}{follows}"), now + TOLD_FOR_S));
                }
                let line = if stings {
                    "pepper spray stopped someone"
                } else {
                    "a net caught someone"
                };
                context.ports.telemetry.log(Severity::Info, "play", line);
                if stings {
                    self.noise.make(NoiseKind::Coughs, at.to_ecef(), 0.0);
                    return None;
                }
                self.noise.make(NoiseKind::Gasp, at.to_ecef(), 0.0);
                let net_id = context.world.get::<Replicated>(entity)?.id;
                Some((id, entity, net_id))
            }
        }
    }

    /// Takes the paint off someone. Returns false while they lie limp and
    /// have no figure to take it off.
    pub(in crate::play::server) fn wash(entity: Entity, was: [f32; 4], world: &mut World) -> bool {
        world.get::<Appearance>(entity).is_none() || Person::recolor(entity, was, world).is_some()
    }

    /// Where someone with the number `id` stands, while they are held.
    pub(in crate::play::server) fn still_held(&self, id: u64) -> Option<ow_geo::Geodetic> {
        self.town
            .people
            .iter()
            .find(|person| person.id == id && person.composure.is_held())
            .map(|person| person.place)
    }

    /// Whether a player stands within `reach_m` of a place, on foot with
    /// their hands free.
    pub(in crate::play::server) fn reaches_down(
        player: &Player,
        place: ow_geo::Geodetic,
        reach_m: f64,
    ) -> Option<f64> {
        let (over_m, up_m) = apart(player.place, place);
        (Self::has_hands_free(player) && over_m <= reach_m && up_m.abs() <= reach_m)
            .then_some(over_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_hits_the_part_it_is_level_with() {
        assert_eq!(region_at(0.95), Region::Head);
        assert_eq!(region_at(0.7), Region::Torso);
        assert_eq!(region_at(0.2), Region::Legs);
    }
}
