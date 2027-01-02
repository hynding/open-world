//! What players see of the missions of others.
//!
//! Several groups can be at the same place on the same mission, each with its own people and
//! things. If everybody saw all of them the place would fill up with doubles. So each player
//! sees everybody and everything once: as it is in the mission they are on, or else as it
//! stands there for whoever comes by, or else as it is with one of the groups. The other
//! doubles are not there for them: they are not told of them, do not walk against them and
//! cannot touch them.
//!
//! What there is only one of is there for everybody. The vehicles of a mission are, too, and
//! stand beside one another: see [`crate::play::server::stage`].

use super::Role;
use crate::ServerContext;
use crate::play::server::town::Person;
use crate::play::server::{PlayServer, Player};
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_session::{NetId, Replicated};
use std::collections::BTreeMap;

/// How near a player one of several doubles has to be for the others not to be there, in
/// metres. Farther off nobody can tell who somebody is.
const TOLD_APART_WITHIN_M: f64 = 300.0;

/// What is there for some and not for others, as a resource of the server's world: for each
/// player what they are not shown, in the order of the identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Unseen(pub(crate) BTreeMap<PeerId, Vec<NetId>>);

impl Unseen {
    /// What one player is not shown.
    pub fn of(&self, peer: PeerId) -> &[NetId] {
        self.0.get(&peer).map_or(&[], Vec::as_slice)
    }
}

/// What a mission has made of somebody in the town.
#[derive(Debug, Clone, Default)]
pub(in crate::play::server) struct Share {
    /// Who they are in it, whichever of its runs they are in; `None` for everybody else.
    own: Option<u64>,
    /// Those who are on it with them, or were when they were let go.
    with: Vec<PeerId>,
    /// Those for whom they are not there, as another is.
    hidden_from: Vec<PeerId>,
    /// Whether they are not there for anybody who has nothing to do with the missions, either.
    is_double: bool,
}

impl Share {
    /// That of whoever is like somebody else, by their number.
    pub(in crate::play::server) fn of(own: u64) -> Self {
        Self {
            own: Some(own),
            ..Self::default()
        }
    }
}

impl Person {
    /// Everything that is drawn of them.
    fn all_shown(&self) -> impl Iterator<Item = Entity> + '_ {
        let limbs = self.ragdoll.iter().flat_map(|ragdoll| ragdoll.limbs());
        let things = self.things();
        std::iter::once(self.entity)
            .chain(limbs.copied())
            .chain(things)
    }

    /// Whether whoever looks on from elsewhere sees another in their place.
    pub(in crate::play::server) fn is_double(&self) -> bool {
        self.share.is_double
    }

    /// Those for whom they are not there.
    pub(in crate::play::server) fn hidden_from(&self) -> &[PeerId] {
        &self.share.hidden_from
    }

    /// Whether they are not there for a player.
    pub(in crate::play::server) fn is_hidden_from(&self, peer: PeerId) -> bool {
        self.share.hidden_from.contains(&peer)
    }
}

/// One of several who are the same, or of several things.
struct Double {
    /// Where it is, in Earth-centred metres.
    at: DVec3,
    /// The mission it stands there for, if nobody is on that with it.
    stands: Option<usize>,
    /// Whether the run it belongs to is on.
    is_on: bool,
    /// The place of that run among the missions.
    run: usize,
    with: Vec<PeerId>,
}

impl PlayServer {
    /// The number of who somebody is who has or had a part in a mission under another: see
    /// [`Role`]. Everybody else is who they are.
    pub(in crate::play::server) fn own_of(&self, id: u64) -> u64 {
        let aboard = self.town.passengers.iter().map(|it| it.person());
        let mut people = self.town.people.iter().chain(aboard);
        let person = people.find(|person| person.id == id);
        let own = person.and_then(|person| person.share.own);
        own.unwrap_or_else(|| self.missions.own_of(id))
    }

    /// Where somebody is whom a player knows, by the number of who they are: whoever of them is
    /// there for that player.
    pub(in crate::play::server) fn whereabouts(
        &self,
        player: &Player,
        own: u64,
    ) -> Option<Geodetic> {
        let people = self.town.people.iter();
        let mut theirs = people.filter(|person| person.share.own == Some(own));
        let there = theirs.find(|person| !person.is_hidden_from(player.peer));
        there
            .map(|person| person.place)
            .or_else(|| self.town.place_of(own))
    }

    /// Which mission a player is on, by the place of their run, and of the one that is offered.
    fn run_of(&self, player: &Player) -> Option<(usize, Option<usize>)> {
        let index = self.on_mission(player)?.index;
        Some((index, self.missions.offers.get(index)?.of))
    }

    /// Whether a player has nothing to do with somebody who stands there to offer a mission:
    /// they are on it, or on one in which that somebody is with them.
    pub(super) fn has_own(&self, player: &Player, standing: usize, role: &Role) -> bool {
        let Some((index, of)) = self.run_of(player) else {
            return false;
        };
        let cast = self.missions.offers.get(index).map(|run| &run.cast);
        of == Some(standing)
            || cast.is_some_and(|cast| {
                let mut cast = cast.iter();
                cast.any(|it| it.own == role.own && it.spot.is_some())
            })
    }

    /// Which of some doubles is there for a player, or for somebody from elsewhere where that is
    /// `None`: the lowest comes first, `None` for one that never is.
    fn rank(&self, player: Option<&Player>, double: &Double) -> Option<(u8, usize)> {
        let is_theirs = player.is_some_and(|it| double.with.contains(&it.peer));
        if is_theirs {
            // Who has just left them is seen off.
            return Some((u8::from(!double.is_on), 0));
        }
        let run = player.and_then(|player| self.run_of(player));
        let Some(standing) = double.stands else {
            // Whoever is on the same mission has to do with their own people only.
            let course = |index: usize| self.missions.offers.get(index).map(|it| it.course);
            let is_same = run.is_some_and(|(index, _)| course(index) == course(double.run));
            return match double.is_on {
                true => (!is_same).then_some((5, double.run)),
                false => Some((6, double.run)),
            };
        };
        if run.is_some_and(|(_, of)| of == Some(standing)) {
            return None;
        }
        let rank = match player {
            Some(player) if player.jobs.seeks == Some(standing) => 2,
            Some(player) if self.may_take_on(player, standing) => 3,
            _ => 4,
        };
        Some((rank, standing))
    }

    /// For which of the players each of some doubles is not there.
    fn hidden_from(&self, doubles: &[Double]) -> Vec<Vec<PeerId>> {
        let mut hidden = vec![Vec::new(); doubles.len()];
        for (peer, player) in &self.players {
            let here = player.place.to_ecef();
            let ranks: Vec<Option<(u8, usize)>> = (doubles.iter())
                .map(|double| self.rank(Some(player), double))
                .collect();
            let near = doubles.iter().zip(&ranks).enumerate();
            let first = near
                .filter(|(_, (double, _))| double.at.distance(here) <= TOLD_APART_WITHIN_M)
                .filter_map(|(at, (_, rank))| Some(((*rank)?, at)))
                .min();
            for (at, (rank, hidden)) in ranks.iter().zip(&mut hidden).enumerate() {
                if rank.is_none() || first.is_some_and(|(_, first)| first != at) {
                    hidden.push(*peer);
                }
            }
        }
        hidden
    }

    /// Notes who of the missions is with whom, and for whom they are not there.
    pub(super) fn share_people(&mut self) {
        let mut doubles: BTreeMap<u64, Vec<(u64, Double)>> = BTreeMap::new();
        let aboard = self.town.passengers.iter().map(|it| it.person());
        for person in self.town.people.iter().chain(aboard) {
            let Some(own) = person.share.own else {
                continue;
            };
            let found = self.missions.who(person.id);
            let found =
                found.and_then(|(index, _)| Some((index, self.missions.offers.get(index)?)));
            let lead = found.and_then(|(_, offer)| offer.by);
            let stands = found
                .map(|(index, _)| index)
                .filter(|index| self.missions.is_standing(*index));
            let with = match lead {
                Some(lead) => self.on_together(lead),
                None if stands.is_some() => Vec::new(),
                None => person.share.with.clone(),
            };
            let double = Double {
                at: person.place.to_ecef(),
                stands,
                is_on: lead.is_some(),
                run: found.map_or(0, |(index, _)| index),
                with,
            };
            doubles.entry(own).or_default().push((person.id, double));
        }
        let mut shares: BTreeMap<u64, Share> = BTreeMap::new();
        for (own, doubles) in doubles {
            let (ids, doubles): (Vec<u64>, Vec<Double>) = doubles.into_iter().unzip();
            let hidden = self.hidden_from(&doubles);
            let ranks = doubles.iter().map(|double| self.rank(None, double));
            let first = (0..).zip(ranks).min_by_key(|(_, rank)| *rank);
            let first = first.map_or(0, |(first, _)| first);
            let with = doubles.into_iter().map(|double| double.with);
            for (at, (id, (with, hidden_from))) in ids.into_iter().zip(with.zip(hidden)).enumerate()
            {
                let share = Share {
                    own: Some(own),
                    with,
                    hidden_from,
                    is_double: at != first,
                };
                shares.insert(id, share);
            }
        }
        let aboard = self.town.passengers.iter_mut().map(|it| it.person_mut());
        for person in self.town.people.iter_mut().chain(aboard) {
            if person.share.own.is_some()
                && let Some(share) = shares.remove(&person.id)
            {
                person.share = share;
            }
        }
    }

    /// The things and objects of missions, and for whom each is not there: whoever is on the same
    /// mission has their own, and everybody else sees those of the first group.
    fn shared_things(&self) -> Vec<(Entity, Vec<PeerId>)> {
        let mut first: BTreeMap<(u32, bool, usize), usize> = BTreeMap::new();
        let mut shared = Vec::new();
        for (run, offer) in self.missions.offers.iter().enumerate() {
            let things = offer.things.iter().enumerate();
            let things = things.filter_map(|(number, it)| Some((false, number, (*it)?)));
            let objects = offer.objects.iter().enumerate();
            let objects = objects.filter_map(|(number, it)| Some((true, number, (*it)?.entity())));
            for (is_object, number, entity) in things.chain(objects) {
                let alike = first.entry((offer.course, is_object, number));
                let is_first = *alike.or_insert(run) == run;
                let others = self.players.iter().filter(|(_, player)| {
                    let on = self.run_of(player).map(|(index, _)| index);
                    let own = on.and_then(|on| self.missions.offers.get(on));
                    if own.is_some_and(|own| own.course == offer.course) {
                        on != Some(run)
                    } else {
                        !is_first
                    }
                });
                shared.push((entity, others.map(|(peer, _)| *peer).collect()));
            }
        }
        shared
    }

    /// Writes down what each player is not shown, as the last thing in a tick.
    pub(in crate::play::server) fn note_unseen(&self, context: &mut ServerContext<'_>) {
        let mut unseen: BTreeMap<PeerId, Vec<NetId>> = BTreeMap::new();
        let mut hide = |world: &World, entity: Entity, from: &[PeerId]| {
            if let Some(shown) = world.get::<Replicated>(entity) {
                for peer in from {
                    unseen.entry(*peer).or_default().push(shown.id);
                }
            }
        };
        let aboard = self.town.passengers.iter().map(|it| it.person());
        for person in self.town.people.iter().chain(aboard) {
            let from = &person.share.hidden_from;
            if !from.is_empty() {
                for entity in person.all_shown() {
                    hide(context.world, entity, from);
                }
            }
        }
        for (entity, from) in self.shared_things() {
            hide(context.world, entity, &from);
        }
        for (entity, from) in self.markers_hidden() {
            hide(context.world, entity, &from);
        }
        for hidden in unseen.values_mut() {
            hidden.sort_unstable();
            hidden.dedup();
        }
        // Who watches somebody sees what they see.
        if let Some(watchers) = context.world.resource::<crate::Watchers>() {
            for (peer, whom) in watchers.iter() {
                if let Some(hidden) = whom.and_then(|whom| unseen.get(&whom)).cloned() {
                    unseen.insert(peer, hidden);
                }
            }
        }
        context.world.insert_resource(Unseen(unseen));
    }
}
