//! Talking somebody down who comes at a player, talking to an officer who is after one, and
//! handcuffs for somebody a player has hold of.
//!
//! Nobody is hurt by any of it. Who listens is settled by how bold they are, what they think of
//! the player, what the player holds, and how often they were asked (`calm.*`).

use super::{Player, apart, given};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::{Angry, CalmRules, Composure, Offence, Stance};
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::SeededRng;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::{BTreeMap, BTreeSet};

/// What the catalogue calls handcuffs.
const HANDCUFFS: &str = "handcuffs";
/// How near somebody in handcuffs one has to be to take them off, in metres.
const CUFFS_REACH_M: f64 = 1.8;
/// How far above or below the player an angry person may stand, in metres.
const LEVEL_M: f64 = 2.5;
/// Who is slower than this stands and waits for an officer, in metres per second.
const STANDS_BELOW_M_S: f32 = 0.5;
/// How long a player is told what came of it, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// Mixed into the numbers drawn for who listens.
const CALM_SALT: u64 = 0x6361_6C6D;

/// What has come of it in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CalmWatch {
    /// Where those are who come at a player.
    pub angry: Vec<Geodetic>,
    /// How many times somebody was talked down, and how many times somebody did not listen.
    pub calmed: u32,
    /// See [`CalmWatch::calmed`].
    pub unheard: u32,
    /// How many times an officer let a player off, and how many times one gave up to an officer.
    pub let_off: u32,
    /// See [`CalmWatch::let_off`].
    pub gave_up: u32,
    /// How many people players have put handcuffs on, and where those are who wear some.
    pub cuffed: u32,
    /// See [`CalmWatch::cuffed`].
    pub in_cuffs: Vec<Geodetic>,
}

/// Somebody in handcuffs.
struct Cuffed {
    id: u64,
    left_s: f64,
    /// Whose handcuffs they are.
    by: PeerId,
}

/// Who was asked to calm down, and who wears handcuffs.
#[derive(Default)]
pub(in crate::play::server) struct Calming {
    pub(in crate::play::server) rules: CalmRules,
    /// How often each player has asked each person, and when they may again, in seconds of play.
    asked: BTreeMap<(PeerId, u64), (u32, f64)>,
    /// When each person last came at each player, in seconds of play.
    came_at: BTreeMap<(PeerId, u64), f64>,
    /// When an officer last let each player off.
    let_off_s: BTreeMap<PeerId, f64>,
    cuffed: Vec<Cuffed>,
    draws: u64,
    watch: CalmWatch,
}

impl Calming {
    pub(in crate::play::server) fn new(rules: CalmRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Whether somebody came at a player a moment ago.
    fn has_come_at(&self, peer: PeerId, id: u64, seconds: f64) -> bool {
        self.came_at
            .get(&(peer, id))
            .is_some_and(|at_s| seconds - at_s < self.rules.attacked_s)
    }

    /// Lets go of what was kept of a player who has left.
    pub(in crate::play::server) fn forget(&mut self, peer: PeerId) {
        self.asked.retain(|(of, _), _| *of != peer);
        self.came_at.retain(|(of, _), _| *of != peer);
        self.let_off_s.remove(&peer);
    }

    /// How many handcuffs of a player somebody wears.
    pub(in crate::play::server) fn in_use_of(&self, peer: PeerId) -> u32 {
        let theirs = self.cuffed.iter().filter(|one| one.by == peer);
        u32::try_from(theirs.count()).unwrap_or(u32::MAX)
    }

    fn draw(&mut self) -> f64 {
        self.draws += 1;
        SeededRng::new(CALM_SALT).fork(self.draws).next_f64()
    }
}

/// What the use control would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offer {
    /// Put handcuffs on whoever the player has hold of.
    Cuff(u64),
    /// Talk down whoever comes at the player.
    TalkDown(u64),
    /// Talk to the officer of this place in the list.
    Officer(usize),
    /// Take the handcuffs off somebody.
    TakeOff(u64),
}

impl PlayServer {
    /// Whether somebody came at a player or at a friend of theirs a moment ago, so that holding
    /// them back is no offence.
    pub(super) fn has_come_at_one_of(&self, peer: PeerId, id: u64, seconds: f64) -> bool {
        let friends = self.friends.of(peer).iter().map(|(friend, _)| *friend);
        let mut all = std::iter::once(peer).chain(friends);
        all.any(|one| self.calming.has_come_at(one, id, seconds))
    }

    /// What a player has, as it is kept, with the handcuffs that somebody wears: whoever wears
    /// them is not kept.
    pub(in crate::play::server) fn belongings_kept(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Vec<(String, u32)> {
        let mut all = Self::own_belongings(player);
        let worn = self.calming.in_use_of(peer);
        if worn > 0 {
            match all.iter_mut().find(|(item, _)| item == HANDCUFFS) {
                Some((_, count)) => *count += worn,
                None => all.push((HANDCUFFS.to_owned(), worn)),
            }
        }
        all
    }

    /// What the use control would do for a player about one of these, if anything.
    fn calm_offer(&self, peer: PeerId, player: &Player, seconds: f64) -> Option<Offer> {
        let calming = &self.calming;
        let rules = &calming.rules;
        if rules.enabled < 0.5 || !Self::has_hands_free(player) {
            return None;
        }
        if let Some(id) = player.holds {
            return (player.inventory.count(HANDCUFFS) > 0).then_some(Offer::Cuff(id));
        }
        // Whoever kneels down to somebody with a first aid kit does that first.
        if self.may_treat(player) {
            return None;
        }
        let near = |at: Geodetic, reach_m: f64| {
            let (away_m, up_m) = apart(player.place, at);
            (away_m <= reach_m && up_m.abs() < LEVEL_M).then_some(away_m)
        };
        let angry = self.town.people.iter().filter(|person| {
            let waits = calming.asked.get(&(peer, person.id));
            // Whoever goes for a friend listens as well.
            (person.foe).is_some_and(|foe| foe == peer || self.friends.are(peer, foe))
                && person.composure.is_fighting()
                && waits.is_none_or(|(_, from_s)| seconds >= *from_s)
        });
        let nearest = angry
            .filter_map(|person| Some((near(person.place, rules.reach_m)?, person.id)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = nearest {
            return Some(Offer::TalkDown(id));
        }
        let wears = |id: u64| calming.cuffed.iter().any(|one| one.id == id);
        self.town
            .people
            .iter()
            .find(|person| wears(person.id) && near(person.place, CUFFS_REACH_M).is_some())
            .map(|person| Offer::TakeOff(person.id))
    }

    /// The officer a player may talk to who stands still and lets them come. Whoever runs means
    /// to get away, and a door or a car at hand comes first.
    fn officer_offer(&self, peer: PeerId, player: &Player) -> Option<Offer> {
        let rules = &self.calming.rules;
        let may = rules.enabled >= 0.5
            && player.holds.is_none()
            && player.speed_m_s.abs() < STANDS_BELOW_M_S
            && Self::has_hands_free(player);
        may.then(|| self.officer_to_talk_to(peer, player.place, rules.officer_reach_m))
            .flatten()
            .map(Offer::Officer)
    }

    /// What a player is told who could talk to an officer.
    pub(in crate::play::server) fn officer_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        self.officer_offer(peer, player)
            .map(|_| "Press E to talk to the officer".to_owned())
    }

    /// The use control about an officer. Returns whether the press was used up.
    pub(in crate::play::server) fn use_officer(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let player = self.players.get(&peer);
        let offer = player.and_then(|player| self.officer_offer(peer, player));
        offer.is_some_and(|offer| self.takes_offer(peer, offer, context))
    }

    fn name_of_person(&self, id: u64) -> String {
        let mut people = self.town.people.iter();
        let person = people.find(|person| person.id == id);
        person.map_or_else(String::new, |person| given(&person.identity).to_owned())
    }

    /// What a player is told who could do one of these.
    pub(in crate::play::server) fn calm_prompt(
        &self,
        peer: PeerId,
        player: &Player,
        seconds: f64,
    ) -> Option<String> {
        let offer = self.calm_offer(peer, player, seconds)?;
        // What was just said comes first, unless somebody comes at them.
        Some(match offer {
            Offer::Cuff(id) => format!("Press E to put handcuffs on {}", self.name_of_person(id)),
            Offer::TalkDown(id) => format!("Press E to talk {} down", self.name_of_person(id)),
            Offer::Officer(_) => "Press E to talk to the officer".to_owned(),
            Offer::TakeOff(id) => {
                let name = self.name_of_person(id);
                format!("Press E to take the handcuffs off {name}")
            }
        })
    }

    /// The use control about one of these. Returns whether the press was used up.
    pub(in crate::play::server) fn use_calm(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let seconds = context.clock.simulated_seconds();
        let offer = self
            .players
            .get(&peer)
            .and_then(|player| self.calm_offer(peer, player, seconds));
        offer.is_some_and(|offer| self.takes_offer(peer, offer, context))
    }

    fn takes_offer(&mut self, peer: PeerId, offer: Offer, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let said = match offer {
            Offer::Cuff(id) => self.puts_cuffs_on(peer, id, context),
            Offer::TalkDown(id) => self.talks_down(peer, id, seconds),
            Offer::Officer(index) => self.talks_to_officer(peer, index, context),
            Offer::TakeOff(id) => self.takes_cuffs_off(peer, id),
        };
        let line = format!("a player is told: {said}");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, seconds + TOLD_FOR_S));
        }
        true
    }

    fn talks_down(&mut self, peer: PeerId, id: u64, seconds: f64) -> String {
        let rules = self.calming.rules;
        let name = self.name_of_person(id);
        let asked = self.calming.asked.get(&(peer, id)).map_or(0, |was| was.0);
        let roll = self.calming.draw();
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        // Whoever talks has their hands down.
        player.fighter.bout.call_off();
        let held = player.inventory.held(&self.town.catalogue);
        let is_armed =
            held.is_some_and(|item| item.swing.harm_times > 1.0 || item.launcher.is_some());
        let likes = player.regard.stance(id, &self.town.regard) == Stance::Friend;
        let mut people = self.town.people.iter_mut();
        let Some(person) = people.find(|person| person.id == id) else {
            return String::new();
        };
        let angry = Angry {
            boldness: person.identity.traits.boldness,
            likes,
            is_armed,
            asked,
        };
        if roll < rules.listens(&angry) {
            person.foe = None;
            person.fighter.bout.call_off();
            person.composure = Composure::Returning;
            self.calming.asked.remove(&(peer, id));
            self.calming.watch.calmed += 1;
            return format!("{name}: All right. Just leave me alone.");
        }
        let again_s = seconds + rules.again_after_s.max(0.0);
        self.calming
            .asked
            .insert((peer, id), (asked.saturating_add(1), again_s));
        self.calming.watch.unheard += 1;
        if is_armed {
            format!("{name} will not listen while you hold that.")
        } else {
            format!("{name} does not listen. Step back and ask again.")
        }
    }

    fn talks_to_officer(
        &mut self,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.calming.rules;
        let law = self.town.law;
        let seconds = context.clock.simulated_seconds();
        let roll = self.calming.draw();
        let was_s = self.calming.let_off_s.get(&peer);
        let is_first = was_s.is_none_or(|was_s| seconds - was_s > rules.officer_again_s);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let is_grave = player.attention.heat() >= law.second_at;
        if is_first && !is_grave && roll < rules.officer_share {
            let worst = player.attention.is_let_off(&law);
            self.calming.let_off_s.insert(peer, seconds);
            self.calming.watch.let_off += 1;
            self.officer_ends_search(peer, index, context);
            let why = worst.map_or(String::new(), |worst| format!(" {}", sorry_for(worst)));
            return format!("The officer hears you out.{why} This time it stays at a warning.");
        }
        let (cents, _) = player.attention.gives_up(rules.gives_up_share, &law);
        player.inventory.money_cents -= cents;
        self.calming.watch.gave_up += 1;
        self.town.law_watch.stopped += 1;
        self.town.law_watch.penalties_cents += cents;
        self.officer_ends_search(peer, index, context);
        let paid = ow_inventory::money_text(cents);
        format!("The officer is glad that you came by yourself. Penalty: {paid}.")
    }

    fn puts_cuffs_on(&mut self, peer: PeerId, id: u64, context: &mut ServerContext<'_>) -> String {
        let seconds = context.clock.simulated_seconds();
        let hold_s = self.calming.rules.cuffs_s.max(1.0);
        let name = self.name_of_person(id);
        let is_due = self.town.is_thief(id) || self.has_come_at_one_of(peer, id, seconds);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let mut people = self.town.people.iter_mut();
        let Some(person) = people.find(|person| person.id == id && person.composure.is_held())
        else {
            return format!("{name} got free of you.");
        };
        if player.inventory.remove(HANDCUFFS, 1).is_err() {
            return String::new();
        }
        player.holds = None;
        person.composure = Composure::Held { left_s: hold_s };
        person.is_cuffed = true;
        self.calming.cuffed.push(Cuffed {
            id,
            left_s: hold_s,
            by: peer,
        });
        self.calming.watch.cuffed += 1;
        let follows = if is_due {
            " They will stay here until they have calmed down."
        } else {
            self.offend_by(peer, id, Offence::Push, context)
        };
        format!("{name} is in handcuffs.{follows}")
    }

    fn takes_cuffs_off(&mut self, peer: PeerId, id: u64) -> String {
        let name = self.name_of_person(id);
        self.calming.cuffed.retain(|one| one.id != id);
        let mut people = self.town.people.iter_mut();
        if let Some(person) = people.find(|person| person.id == id) {
            person.is_cuffed = false;
            person.composure = Composure::Returning;
        }
        if let Some(player) = self.players.get_mut(&peer) {
            let _ = player.inventory.add(HANDCUFFS, 1, &self.town.catalogue);
        }
        format!("The handcuffs are off {name}.")
    }

    /// One tick of those who are angry with players and those who wear handcuffs.
    pub(in crate::play::server) fn step_calming(
        &mut self,
        dt: f64,
        seconds: f64,
        world: &mut World,
    ) {
        let keeps_s = self.calming.rules.attacked_s.max(0.0);
        let came_at = &mut self.calming.came_at;
        came_at.retain(|_, at_s| seconds - *at_s < keeps_s);
        let mut angry = Vec::new();
        for person in &self.town.people {
            if let Some(peer) = person.foe {
                came_at.insert((peer, person.id), seconds);
                angry.push(person.place);
            }
        }
        // Once they have let it be, they are asked afresh.
        let asked = &mut self.calming.asked;
        let coming: BTreeSet<u64> = came_at.keys().map(|(_, id)| *id).collect();
        asked.retain(|(_, id), _| coming.contains(id));
        let mut dropped = Vec::new();
        let mut gone = Vec::new();
        let mut in_cuffs = Vec::new();
        let people = &mut self.town.people;
        self.calming.cuffed.retain_mut(|one| {
            let Some(person) = people.iter_mut().find(|person| person.id == one.id) else {
                gone.push(one.by);
                return false;
            };
            one.left_s -= dt;
            if one.left_s > 0.0 && person.composure.is_held() {
                in_cuffs.push(person.place);
                return true;
            }
            person.is_cuffed = false;
            if person.composure.is_held() {
                person.composure = Composure::Returning;
            }
            dropped.push(person.place);
            false
        });
        // Nobody is near enough to see whoever wore them: they are back with their owner.
        for peer in gone {
            if let Some(player) = self.players.get_mut(&peer) {
                let _ = player.inventory.add(HANDCUFFS, 1, &self.town.catalogue);
            }
        }
        // They have worked themselves free, and the handcuffs lie there.
        for place in dropped {
            if let Some(item) = self.town.catalogue.get(HANDCUFFS) {
                let _ = self
                    .equipment
                    .lay(item, 1, (place, (0.0, 0.0)), seconds, world);
            }
        }
        self.calming.watch.angry = angry;
        self.calming.watch.in_cuffs = in_cuffs;
        world.insert_resource(self.calming.watch.clone());
    }
}

/// Whether this is what somebody is told who can talk down whoever comes at them.
pub(in crate::play::server) fn is_talking_down(prompt: &str) -> bool {
    prompt.starts_with("Press E to talk ") && prompt.ends_with(" down")
}

/// What an officer says of something they let pass.
fn sorry_for(offence: Offence) -> &'static str {
    match offence {
        Offence::Push | Offence::Strike => "Keep your hands to yourself.",
        Offence::Speeding | Offence::RedLight | Offence::Flee => "Drive carefully.",
        _ => "Do not do that again.",
    }
}
