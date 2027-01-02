//! People of missions who ring a player up or write to them, and how the missions they have
//! been through went.
//!
//! The first talk of a mission may be a call. Once what it comes after has been, and the player
//! has been on nothing for a while, their phone rings, and the key that takes it out answers.
//! Whoever lets it ring is rung again later, and can ring back from the lists of jobs and of the
//! people they know. In the middle of a mission the phone rings until somebody who is on it
//! answers. What somebody writes is shown, and kept with the other messages of the phone.

use super::{Jobs, Missions, Offer, TOLD_FOR_S, page_after, page_of};
use crate::ServerContext;
use crate::play::server::town::{PER_PAGE, Panel};
use crate::play::server::{PlayServer, Player};
use ow_port_net::PeerId;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, VecDeque};

/// How often a phone that rings does so, in seconds.
const BUZZ_EVERY_S: f64 = 2.5;
/// How long a player is on a mission the session was started for before they are rung up about
/// it, in seconds.
const RINGS_AT_ONCE_S: f64 = 1.0;
/// The most messages that wait for a phone to have a signal.
const MOST_WAITING: usize = 16;

/// A phone that rings.
#[derive(Debug, Clone, PartialEq)]
struct Ring {
    /// The mission it is about, by its place among those of the world and by its word.
    index: usize,
    mission: String,
    /// Which member of its cast rings.
    member: usize,
    /// How long it goes on, and how long until it is heard again, in seconds.
    left_s: f64,
    buzz_s: f64,
}

/// What somebody is rung up about and written.
#[derive(Debug, Clone, Default)]
pub(super) struct Calls {
    ring: Option<Ring>,
    /// How long they have been on nothing, in seconds.
    free_s: f64,
    /// How long it is until each that nobody answered rings again, in seconds, by the word of
    /// its mission, and in the middle of one by that and the step.
    rests_s: BTreeMap<String, f64>,
    /// What was written to them and has not been shown.
    written: VecDeque<String>,
    /// Whether it was they who rang, the last time they spoke on the phone.
    dialled: bool,
}

impl Calls {
    /// The mission somebody rings them up about now.
    pub(super) fn ringing(&self) -> Option<&String> {
        self.ring.as_ref().map(|ring| &ring.mission)
    }

    pub(super) fn forget_ring(&mut self) {
        self.ring = None;
    }

    /// Takes in what somebody writes to them.
    pub(super) fn write(&mut self, words: String) {
        if self.written.len() < MOST_WAITING {
            self.written.push_back(words);
        }
    }
}

/// What the calls of a step in the middle of a mission are known by.
fn of_step(mission: &str, step: Option<usize>) -> String {
    format!("{mission} {}", step.unwrap_or(0))
}

impl Jobs {
    /// What came of the missions they have been through.
    pub(in crate::play::server) fn past(&self) -> &ow_scenario::Past {
        &self.past
    }

    /// Whether it was they who rang, the last time they spoke on the phone.
    pub(in crate::play::server) fn has_dialled(&self) -> bool {
        self.calls.dialled
    }
}

impl Missions {
    /// Everybody in a mission here: which offer they are in, and their number in its cast.
    fn all_cast(&self) -> impl Iterator<Item = (&Offer, usize, &super::Role)> {
        let of = |offer: &'_ Offer| (0..offer.cast.len()).collect::<Vec<_>>();
        self.offers.iter().flat_map(move |offer| {
            let members = of(offer).into_iter();
            members.filter_map(move |member| Some((offer, member, offer.cast.get(member)?)))
        })
    }

    /// The number of who somebody is who has a part in a mission under another: see
    /// [`super::Role`]. Everybody else is who they are.
    pub(in crate::play::server) fn own_of(&self, id: u64) -> u64 {
        let found = self.all_cast().find(|(.., role)| role.id == id);
        found.map_or(id, |(.., role)| role.own)
    }

    /// The number that somebody who has a part in missions is about under now, if they are.
    pub(in crate::play::server) fn about_as(&self, own: u64) -> u64 {
        let mut all = self.all_cast().filter(|(.., role)| role.own == own);
        all.find(|(.., role)| role.spot.is_some())
            .map_or(own, |(.., role)| role.id)
    }

    /// What somebody who has a part in missions is called.
    pub(in crate::play::server) fn name_of(&self, own: u64) -> Option<&str> {
        let mut all = self.all_cast();
        let (offer, member, _) = all.find(|(.., role)| role.own == own)?;
        Some(&offer.scenario.plot.cast.get(member)?.name)
    }
}

impl PlayServer {
    /// Whether a player's phone can ring and they can talk on it.
    pub(super) fn may_ring(&self, player: &Player) -> bool {
        player.world_known
            && player.hurt.is_none()
            && player.asleep.is_none()
            && !player.is_over
            && self.has_signal(player)
    }

    /// Who rings a player up in the middle of the mission they are on, if that waits for it.
    pub(super) fn rings_from(&self, player: &Player) -> Option<usize> {
        let spoken = self.on_mission(player)?.runner.talk()?;
        spoken.talk.by_phone.then_some(spoken.member)
    }

    /// Who would ring a player up now, and about what: the mission, and who of its cast.
    fn ring_due(&self, peer: PeerId, player: &Player) -> Option<(usize, usize)> {
        if !self.may_ring(player) || player.panel != Panel::Closed {
            return None;
        }
        let calls = &player.jobs.calls;
        let rests = |id: &str| calls.rests_s.contains_key(id);
        if let Some(on) = self.on_mission(player) {
            let member = self.rings_from(player)?;
            let call = of_step(&on.runner.scenario().id, on.runner.current_step());
            return (!rests(&call)).then_some((on.index, member));
        }
        // Whoever is shown how the last one ended, or looks for somebody, is left to it.
        if player.jobs.seeks.is_some() {
            return None;
        }
        let rings_after_s = self.missions.rules.rings_after_s;
        self.missions
            .offers
            .iter()
            .enumerate()
            .find_map(|(index, offer)| {
                let from_s = if offer.rings_at_once {
                    RINGS_AT_ONCE_S
                } else {
                    rings_after_s
                };
                let is_due = offer.scenario.is_offered_by_phone()
                    && calls.free_s >= from_s
                    && !rests(&offer.scenario.id)
                    && self.may_take_on(peer, player, index);
                Some((index, offer.giver.filter(|_| is_due)?))
            })
    }

    /// The mission that somebody would ring a player up about, if they have one for them.
    pub(in crate::play::server) fn would_ring(
        &self,
        peer: PeerId,
        player: &Player,
        own: u64,
    ) -> Option<usize> {
        let offers = self.missions.offers.iter().enumerate();
        let mut theirs = offers.filter(|(_, offer)| {
            let giver = offer.giver.and_then(|giver| offer.cast.get(giver));
            offer.scenario.is_offered_by_phone() && giver.is_some_and(|it| it.own == own)
        });
        theirs
            .find(|(index, _)| self.may_ring(player) && self.may_take_on(peer, player, *index))
            .map(|(index, _)| index)
    }

    /// One tick of the phones of those whom somebody rings up or has written to.
    pub(super) fn ring_phones(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let (for_s, again_s, back_s) = (
            self.missions.rules.rings_for_s,
            self.missions.rules.rings_again_s,
            self.missions.rules.rings_back_s,
        );
        for peer in self.players.keys().copied().collect::<Vec<_>>() {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            let is_free = player.world_known && self.is_free_to_join(player);
            let (can, due) = (self.may_ring(player), self.ring_due(peer, player));
            let on_step = (self.on_mission(player)).map(|on| on.runner.current_step());
            let id = due.and_then(|(index, _)| self.missions.offers.get(index));
            let id = id.map(|offer| offer.scenario.id.clone());
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let here = player.place.to_ecef();
            let calls = &mut player.jobs.calls;
            calls.free_s = if is_free { calls.free_s + dt } else { 0.0 };
            calls.rests_s.retain(|_, left_s| {
                *left_s -= dt;
                *left_s > 0.0
            });
            let is_silent = (player.said.as_ref()).is_none_or(|(_, until_s)| seconds >= *until_s);
            if can
                && is_silent
                && let Some(words) = calls.written.pop_front()
            {
                player.said = Some((words, seconds + TOLD_FOR_S));
                self.noise.make(NoiseKind::Buzz, here, 0.0);
                continue;
            }
            // It stops once it is not about that any more, as when a friend has answered.
            let is_same =
                |ring: &Ring| due.is_some_and(|(at, who)| (ring.index, ring.member) == (at, who));
            let Some(ring) = calls.ring.as_mut().filter(|ring| is_same(ring)) else {
                calls.ring = None;
                if let (Some((index, member)), Some(mission)) = (due, id)
                    && is_silent
                    && calls.written.is_empty()
                {
                    calls.ring = Some(Ring {
                        index,
                        mission,
                        member,
                        left_s: for_s,
                        buzz_s: 0.0,
                    });
                }
                continue;
            };
            ring.left_s -= dt;
            ring.buzz_s -= dt;
            let cast = self.missions.offers.get(ring.index);
            let cast = cast.and_then(|offer| offer.scenario.plot.cast.get(ring.member));
            let name = cast.map_or("", |member| member.name.as_str());
            if ring.left_s <= 0.0 {
                let (missed, rests_s) = match on_step {
                    Some(step) => (of_step(&ring.mission, step), back_s),
                    None => (ring.mission.clone(), again_s),
                };
                calls.rests_s.insert(missed, rests_s);
                calls.ring = None;
                player.said = Some((
                    format!("You missed a call from {name}."),
                    seconds + TOLD_FOR_S,
                ));
            } else if ring.buzz_s <= 0.0 {
                ring.buzz_s = BUZZ_EVERY_S;
                let until_s = seconds + ring.left_s.min(BUZZ_EVERY_S + 0.5);
                player.said = Some((format!("{name} is calling. Press N to answer."), until_s));
                self.noise.make(NoiseKind::PhoneRings, here, 0.0);
            }
        }
    }

    /// A player answers their phone. Returns whether it rang.
    pub(in crate::play::server) fn answer_call(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(ring) = player.jobs.calls.ring.clone() else {
            return false;
        };
        if self.ring_due(peer, player) != Some((ring.index, ring.member)) {
            return false;
        }
        let back_s = self.missions.rules.rings_back_s;
        let on = self.on_mission(player);
        let call = on.map(|on| of_step(&ring.mission, on.runner.current_step()));
        if call.is_none() && !self.asks(peer, ring.index) {
            return false;
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.jobs.calls.ring = None;
            player.jobs.calls.dialled = false;
            // Whoever hangs up is not rung again that moment.
            player
                .jobs
                .calls
                .rests_s
                .extend(call.map(|call| (call, back_s)));
            player.said = None;
            player.panel = Panel::Job;
        }
        true
    }

    /// A player rings somebody up who has a mission for them, maybe one they have been through
    /// and do again.
    pub(in crate::play::server) fn ring_back(&mut self, peer: PeerId, index: usize) {
        let id = self.missions.offers.get(index);
        let id = id.map(|offer| offer.scenario.id.clone());
        let can = self.players.get(&peer).is_some_and(|it| self.may_ring(it));
        let (Some(player), Some(id)) = (self.players.get_mut(&peer), id) else {
            return;
        };
        if !can {
            return;
        }
        let is_done = player.jobs.is_done_with(&id);
        if is_done {
            player.jobs.again.insert(id.clone());
        }
        player.jobs.calls.dialled = true;
        let may = (self.players.get(&peer)).is_some_and(|it| self.may_take_on(peer, it, index));
        if may {
            self.asks(peer, index);
        } else if let Some(player) = self.players.get_mut(&peer).filter(|_| is_done) {
            player.jobs.again.remove(&id);
        }
    }

    /// Has somebody who was asked on the phone and did not take it on be left alone for a while.
    pub(super) fn hung_up(&mut self, peer: PeerId, index: usize) {
        let again_s = self.missions.rules.rings_again_s;
        let offer = self.missions.offers.get(index);
        let offer = offer.filter(|offer| offer.scenario.is_offered_by_phone());
        if let (Some(offer), Some(player)) = (offer, self.players.get_mut(&peer)) {
            let id = &offer.scenario.id;
            player.jobs.again.remove(id);
            player.jobs.calls.rests_s.insert(id.clone(), again_s);
        }
    }

    /// How each mission a player has been through ended: what it is called, and what came of it.
    pub(super) fn what_came(&self, player: &Player) -> Vec<String> {
        let offers = self.missions.offers.iter();
        let offered = offers.filter(|offer| offer.giver.is_some());
        offered
            .filter_map(|offer| {
                let went = player.jobs.past.of(&offer.scenario.id)?;
                let mut endings = offer.scenario.plot.endings.iter();
                let ending = endings.find(|it| it.id == went.ending)?;
                Some(format!("{}: {}", offer.scenario.title, ending.text))
            })
            .collect()
    }

    /// The lines of a page of that.
    pub(in crate::play::server) fn what_came_lines(
        &self,
        player: &Player,
        page: usize,
    ) -> Vec<String> {
        page_of(&self.what_came(player), page)
    }

    /// The page that is open after a line of it is chosen.
    pub(in crate::play::server) fn turn_what_came(
        &self,
        peer: PeerId,
        page: usize,
        line: usize,
    ) -> usize {
        let all = self.players.get(&peer).map(|it| self.what_came(it).len());
        if line == PER_PAGE {
            page_after(page, all.unwrap_or(0))
        } else {
            page
        }
    }
}
