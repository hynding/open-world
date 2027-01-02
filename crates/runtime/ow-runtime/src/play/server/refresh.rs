//! Drinking at the fountains along the streets, and buying a bottle from the machines there.
//!
//! A fountain gives breath back and cools whoever is hot, and costs nothing. A machine puts a
//! bottle in the bag, to drink later.

use super::bench::Bench;
use super::offered::Sight;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_built::FittingKind;
use ow_character::{AT_EASE_C, Mode};
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// What a machine sells.
const BOTTLE: &str = "water";
/// Who has at least this share of their breath and is no warmer than this over ease, in degrees
/// Celsius, wants nothing from a fountain.
const FRESH_SHARE: f64 = 0.97;
const WARM_C: f64 = 0.1;

/// What there was to drink, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefreshWatch {
    /// The fountains and machines near the players, each with what it is.
    pub places: Vec<(Geodetic, FittingKind)>,
    /// How many times somebody drank at a fountain.
    pub drinks: u64,
    /// How many bottles came out of machines.
    pub bottles: u64,
}

impl PlayServer {
    fn bottle_cents(&self) -> i64 {
        (self.refresh_rules.bottle_price.max(0.0) * 100.0).round() as i64
    }

    /// The nearest fountain or machine that a player can use.
    fn drink_near(&self, player: &Player) -> Option<FittingKind> {
        if self.refresh_rules.enabled < 0.5
            || !Self::has_hands_free(player)
            || player.character.mode != Mode::OnFoot
        {
            return None;
        }
        let here = player.place.to_ecef();
        let near = |kind: FittingKind| {
            self.damage
                .of_kind_near(kind, player.place, self.refresh_rules.reach_m)
                .map(|thing: Bench| thing.foot.to_ecef().distance(here))
                .filter(|far_m| *far_m <= self.refresh_rules.reach_m)
                .min_by(f64::total_cmp)
                .map(|far_m| (far_m, kind))
        };
        let fountain = near(FittingKind::Fountain).filter(|_| self.wants_drink(player));
        [fountain, near(FittingKind::VendingMachine)]
            .into_iter()
            .flatten()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, kind)| kind)
    }

    /// Whether a player is out of breath or hot.
    pub(super) fn wants_drink(&self, player: &Player) -> bool {
        player.character.stamina_s < self.character_rules.stamina_s * FRESH_SHARE
            || player.warmth.body_c > AT_EASE_C + WARM_C
    }

    /// Has a player drink some water: it gives breath back and cools whoever is hot.
    pub(super) fn drinks_up(&mut self, peer: PeerId) {
        let (rules, full_s) = (self.refresh_rules, self.character_rules.stamina_s);
        if let Some(player) = self.players.get_mut(&peer) {
            let character = &mut player.character;
            character.stamina_s = (character.stamina_s + rules.stamina_s.max(0.0)).min(full_s);
            let hot_c = (player.warmth.body_c - AT_EASE_C).max(0.0);
            player.warmth.body_c -= hot_c.min(rules.cools_c.max(0.0));
        }
    }

    /// What a player could drink or buy from.
    pub(super) fn drink_sight(&self, player: &Player) -> Option<Sight> {
        let kind = self.drink_near(player)?;
        let here = player.place.to_ecef();
        let away_m = |thing: &Bench| thing.foot.to_ecef().distance(here);
        let things = self.damage.of_kind(kind);
        let thing = things.min_by(|a, b| away_m(a).total_cmp(&away_m(b)))?;
        let (long_m, deep_m, high_m) = kind.size_m();
        Some(Sight::spot(
            thing.foot,
            thing.heading_rad,
            (long_m, high_m, deep_m),
        ))
    }

    /// What the use control would do with a fountain or a machine.
    pub(super) fn drink_prompt(&self, player: &Player) -> Option<String> {
        if self.drink_near(player)? == FittingKind::Fountain {
            if !self.has_water_at(player.place) {
                return Some("The fountain is dry: there is no water".to_owned());
            }
            return Some("Press E to drink".to_owned());
        }
        if !self.has_power_at(player.place) {
            return Some("The machine is dark: there is no power".to_owned());
        }
        let price = money_text(self.bottle_cents());
        Some(if player.inventory.money_cents < self.bottle_cents() {
            format!("A bottle of water is {price} and you are short")
        } else if !player.inventory.has_room(BOTTLE, &self.town.catalogue) {
            format!("A bottle of water is {price} and your bag is full")
        } else {
            format!("Press E to buy a bottle of water: {price}")
        })
    }

    /// The use control by a fountain or a machine. Returns whether the press was used up.
    pub(super) fn use_drink(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(kind) = self
            .players
            .get(&peer)
            .and_then(|player| self.drink_near(player))
        else {
            return false;
        };
        let place = self.players.get(&peer).map(|player| player.place);
        let works = place.is_some_and(|place| match kind {
            FittingKind::Fountain => self.has_water_at(place),
            _ => self.has_power_at(place),
        });
        if !works {
            return true;
        }
        let price_cents = self.bottle_cents();
        if kind == FittingKind::Fountain {
            self.drinks_up(peer);
            self.refresh_watch.drinks += 1;
            return true;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        // Whoever is short, or has no room, keeps their money.
        if player.inventory.money_cents < price_cents
            || player
                .inventory
                .add(BOTTLE, 1, &self.town.catalogue)
                .is_err()
        {
            return true;
        }
        if player.inventory.pay(price_cents).is_ok() {
            self.refresh_watch.bottles += 1;
            let line = format!(
                "a player bought a bottle of water for {}",
                money_text(price_cents)
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        true
    }

    /// Says for checks and tools what there is to drink near the players.
    pub(super) fn watch_drinks(&mut self, context: &mut ServerContext<'_>) {
        self.refresh_watch.places.clear();
        for kind in [FittingKind::Fountain, FittingKind::VendingMachine] {
            let there = self.damage.of_kind(kind).map(|thing| (thing.foot, kind));
            self.refresh_watch.places.extend(there);
        }
        context.world.insert_resource(self.refresh_watch.clone());
    }
}
