//! Places where a player tries things out and nothing counts.
//!
//! Whoever begins one of these scenarios puts all that is theirs aside: what they carry, their
//! money and health, where they stood, and what the law and the town think of them. There they
//! have only what they are lent, nobody in reach of the place can be harmed, and the vehicles
//! that stand there never run dry and are put out again once they are wrecked or left far off.
//! As they leave they are where they were, with everything they had and whatever they came by.

use super::town::apart;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_agents::{Attention, Regard};
use ow_bodies::Injuries;
use ow_geo::Geodetic;
use ow_inventory::Inventory;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_scenario::Scenario;

/// What is said of something that stays with whoever it was lent to.
pub(super) const ONLY_LENT: &str = "That is only lent to you.";
/// How long what is said about it is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How often the vehicles are looked over, in ticks.
const TENDED_EVERY_TICKS: u64 = 30;
/// A car or a craft with less of its strength than this is put out anew once nobody is in it,
/// as a share.
const WORN_OUT: f64 = 0.15;
/// How far from its middle a place is safe also for those who do not practise, in metres. What
/// flies reaches farther, over streets where others live.
const SAFE_FOR_ALL_M: f64 = 300.0;
/// How much less than what it offers a place reaches for vehicles, as a share: a car left at
/// the very edge is out of reach on foot.
const LEFT_BEYOND: f64 = 0.95;

/// What a player who practises left behind.
#[derive(Debug, Clone)]
pub(super) struct Practice {
    /// What they carried, with their money.
    pub(super) inventory: Inventory,
    /// Their health.
    pub(super) health: f64,
    /// What of them hurt.
    pub(super) injuries: Injuries,
    /// What the law makes of them.
    pub(super) attention: Attention,
    /// What people think of them.
    pub(super) regard: Regard,
    /// Where they stood.
    pub(super) place: Geodetic,
    /// The way they faced, in radians clockwise from north.
    pub(super) facing_rad: f64,
    /// What they are lent: each item and how many.
    lends: Vec<(String, u32)>,
    /// The middle of the place to practise in, where they come back to, and the way they face
    /// there, in radians clockwise from north.
    start: (Geodetic, f64),
    /// How far it reaches, in metres.
    reach_m: f64,
    /// What it is called.
    title: String,
}

impl Practice {
    /// Where nobody can be harmed, those who only come by included: the middle, how far it
    /// reaches in metres, and its name.
    pub(super) fn area(&self) -> (Geodetic, f64, String) {
        let within_m = self.reach_m.min(SAFE_FOR_ALL_M);
        (self.start.0, within_m, self.title.clone())
    }

    /// What it is called.
    pub(super) fn title(&self) -> &str {
        &self.title
    }

    /// Everything that is theirs as they leave with this in hand.
    fn with_found(
        mut self,
        now: &Inventory,
        catalogue: &ow_inventory::Catalogue,
    ) -> (Self, Inventory) {
        let mut own = self.inventory.clone();
        own.money_cents = own.money_cents.saturating_add(now.money_cents.max(0));
        for stack in now.stacks() {
            let lent = self.lends.iter_mut().find(|(item, _)| *item == stack.item);
            let lent = lent.map_or(0, |(_, count)| *count);
            let found = stack.count.saturating_sub(lent);
            if found > 0 {
                // What there is no room for stays there.
                let _ = own.add(&stack.item, found, catalogue);
            }
        }
        (self, own)
    }
}

impl Player {
    /// How many of an item that they carry are only lent to them.
    pub(super) fn lent(&self, item: &str) -> u32 {
        let practice = self.practice.as_deref();
        let lends = practice.and_then(|it| it.lends.iter().find(|(lent, _)| lent == item));
        let for_now = lends.map_or(0, |(_, count)| *count);
        self.jobs.lent(item).max(for_now)
    }

    /// Whether an item stays with them because it is only lent to them to practise with.
    pub(super) fn keeps_lent(&self, item: &str) -> bool {
        self.practice.is_some() && self.lent(item) > 0
    }

    /// What they carry that is theirs: what they left behind, while they practise.
    pub(super) fn own_inventory(&self) -> &Inventory {
        let practice = self.practice.as_deref();
        practice.map_or(&self.inventory, |it| &it.inventory)
    }
}

impl PlayServer {
    /// Whether a scenario that a player asks for is the place to practise in of this world.
    pub(super) fn practice_as_asked(&self, text: &str) -> Option<Scenario> {
        let own = self.config.practice.as_ref()?;
        let asked = Scenario::parse(text).ok()?;
        (asked.practice.is_some() && asked.to_text() == own.to_text()).then(|| own.clone())
    }

    /// Has a player who is taken to the start of a scenario put aside what is theirs, if it is
    /// a place to practise in.
    pub(super) fn begins_practice(
        &mut self,
        peer: PeerId,
        scenario: &Scenario,
        (from, start): (Geodetic, (Geodetic, f64)),
    ) {
        let Some(practice) = &scenario.practice else {
            return;
        };
        let full = self.character_rules.health;
        let law = self.town.law;
        let catalogue = &self.town.catalogue;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        // Lent things weigh nothing on whoever is to try them.
        let mut lent = Inventory::new(0, f64::INFINITY);
        let lends: Vec<(String, u32)> = (practice.lends.iter())
            .filter(|(item, count)| lent.add(item, *count, catalogue).is_ok())
            .cloned()
            .collect();
        let calm = super::lasting::attention_of(0.0, &law);
        player.practice = Some(Box::new(Practice {
            inventory: std::mem::replace(&mut player.inventory, lent),
            health: std::mem::replace(&mut player.character.health, full),
            injuries: std::mem::take(&mut player.fighter.injuries),
            attention: std::mem::replace(&mut player.attention, calm),
            regard: player.regard.clone(),
            place: from,
            facing_rad: player.character.facing_rad,
            lends,
            start,
            reach_m: practice.reach_m,
            title: scenario.title.clone(),
        }));
        player.panel = super::town::Panel::Closed;
    }

    /// Gives a player who practised back what was theirs. Returns where they were before and
    /// the way they faced. They are not taken there.
    pub(super) fn ends_practice(&mut self, peer: PeerId) -> Option<(Geodetic, f64)> {
        self.is_as_given(peer);
        let catalogue = &self.town.catalogue;
        let player = self.players.get_mut(&peer)?;
        let (before, own) = (player.practice.take()?).with_found(&player.inventory, catalogue);
        player.inventory = own;
        player.character.health = before.health;
        player.fighter.injuries = before.injuries;
        player.attention = before.attention;
        player.regard = before.regard;
        player.panel = super::town::Panel::Closed;
        Some((before.place, before.facing_rad))
    }

    /// Whether a player is where nothing they do counts.
    pub(super) fn practises(&self, peer: PeerId) -> bool {
        let player = self.players.get(&peer);
        player.is_some_and(|player| player.practice.is_some())
    }

    /// One tick of those who practise: whoever goes too far is put back, and the vehicles are
    /// seen to.
    pub(super) fn step_practice(&mut self, context: &mut ServerContext<'_>) {
        let practising: Vec<(PeerId, Geodetic, (Geodetic, f64), f64)> = (self.players.iter())
            .filter(|(_, player)| player.world_known)
            .filter_map(|(peer, player)| {
                let practice = player.practice.as_deref()?;
                Some((*peer, player.place, practice.start, practice.reach_m))
            })
            .collect();
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for (peer, place, (middle, heading_rad), reach_m) in practising {
            if context.clock.tick().0.is_multiple_of(TENDED_EVERY_TICKS) {
                self.tend_props(peer, (middle, reach_m * LEFT_BEYOND), context);
            }
            if apart(middle, place).0 <= reach_m {
                continue;
            }
            self.let_go_of(peer, context);
            self.put_at(peer, middle, heading_rad);
            if let Some(player) = self.players.get_mut(&peer) {
                let words = "That is as far as you can practise. You are back at the start.";
                player.said = Some((words.to_owned(), until_s));
            }
            let line = "a player went beyond where they practise and was put back";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
    }

    /// Fills up the vehicles that are put out for a player who practises, and has those put out
    /// anew that are worn out or were left far off.
    fn tend_props(
        &mut self,
        owner: PeerId,
        (middle, reach_m): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) {
        let is_far = |place: Geodetic| apart(middle, place).0 > reach_m;
        for id in self.stage.put_out_for(owner) {
            let car = (self.cars.iter()).position(|unit| unit.net_id == id && !unit.gone);
            if let Some((index, unit)) =
                car.and_then(|index| Some((index, self.cars.get_mut(index)?)))
            {
                unit.fuel = 1.0;
                if unit.driver.is_none() && (unit.health < WORN_OUT || is_far(unit.place)) {
                    self.send_off_car(index, context);
                    self.stage.put_out_anew(id);
                }
                continue;
            }
            let craft = self.crafts.iter().position(|unit| unit.net_id == id);
            let Some((index, unit)) =
                craft.and_then(|index| Some((index, self.crafts.get_mut(index)?)))
            else {
                // It was broken up, or went under.
                self.stage.put_out_anew(id);
                continue;
            };
            unit.fuel = 1.0;
            let is_worn = unit.is_wrecked() || unit.wear.health < WORN_OUT;
            if unit.rider.is_none() && (is_worn || is_far(unit.place)) {
                self.send_off_craft(index, context);
                self.stage.put_out_anew(id);
            }
        }
    }
}
