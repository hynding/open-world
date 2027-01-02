//! Using what stands about in halls and along the streets: a drink from a water cooler, a tune
//! on a piano, a set on a machine in a gym, a look at a map.
//!
//! What a thing is good for goes by its kind, see [`ow_built::use_of`]. It is asked only of what
//! is right before a player, and only when nothing else is to be done there.

use super::carpentry::from_box_m;
use super::offered::Sight;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_built::{Use, use_of};
use ow_character::{AT_EASE_C, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_sound::NoiseKind;

/// How far before somebody, and at which height, a thing has to be that they use, in metres.
const AHEAD_M: f64 = 0.55;
const AT_M: f64 = 0.8;
/// How far along the way somebody looks what they mean may be, by steps of this, in metres.
const MEANT_TO_M: f64 = 1.4;
const MEANT_STEP_M: f64 = 0.17;

/// How what is used stands to somebody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Before {
    /// Right where they look: they mean it, rather than a seat beside it.
    Meant,
    /// Near to where they reach.
    Near,
}

impl Before {
    /// How near a thing has to be, in metres: to the line along which somebody looks, or to
    /// where they reach.
    fn within_m(self) -> f64 {
        match self {
            Self::Meant => 0.08,
            Self::Near => 0.75,
        }
    }

    /// The places that a thing has to be near to one of, in metres ahead.
    fn ahead_m(self) -> impl Iterator<Item = f64> {
        let (from_m, count) = match self {
            Self::Meant => (MEANT_STEP_M, (MEANT_TO_M / MEANT_STEP_M) as u32),
            Self::Near => (AHEAD_M, 1),
        };
        (0..count).map(move |step| from_m + MEANT_STEP_M * f64::from(step))
    }
}

/// Nothing is used whose foot is farther off than this, in metres.
const FOOT_WITHIN_M: f64 = 4.0;
/// How often somebody can use something, in seconds.
const AGAIN_AFTER_S: f64 = 0.8;
/// How much breath a set on a machine takes, in seconds of sprinting, and how much warmer it
/// makes the body, in degrees Celsius.
const SET_TAKES_S: f64 = 2.5;
const SET_WARMS_C: f64 = 0.12;
/// How fast a trampoline sends somebody up, and towards its middle at most, in metres per
/// second.
const BOUNCES_M_S: f64 = 6.2;
const BOUNCES_ALONG_M_S: f64 = 1.6;
/// How hard somebody lands on its springs, in joules.
const SPRINGS_J: f64 = 300.0;
/// The share of full health that something to eat gives back.
const EATEN_HEALS: f64 = 0.03;
/// What a machine for snacks sells, by what stands on shelves.
const SNACKS: [Prop; 4] = [Prop::Crisps, Prop::SodaCan, Prop::JuiceBox, Prop::Popcorn];
/// What somebody weighs who carries nothing, in kilograms.
const SOMEBODY_KG: f64 = 75.0;
/// For how long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 4.0;

/// What players have used in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UseWatch {
    /// How many times something was used.
    pub used: u32,
    /// What was used last.
    pub last: Option<Use>,
    /// What of the halls near the players can be used: where its foot is, and for what.
    pub near: Vec<(Geodetic, Use)>,
}

/// Something a player can use.
#[derive(Debug, Clone, Copy)]
struct Usable {
    of: Use,
    prop: Prop,
    foot: DVec3,
    heading_rad: f64,
}

/// What a use is offered as.
fn offer(of: Use) -> &'static str {
    match of {
        Use::Drink => "Press E to drink",
        Use::Eat => "Press E to help yourself to something",
        Use::Snack => "Press E to buy a snack",
        Use::Play => "Press E to play a tune",
        Use::Ring => "Press E to ring the bell",
        Use::Train => "Press E to train",
        Use::Bounce => "Press E to bounce",
        Use::Read => "Press E to have a look at it",
        Use::Wash => "Press E to wash",
        Use::Warm => "Press E to get warm and dry",
        Use::Weigh => "Press E to weigh yourself",
        Use::Bank => "Press E to see how much money you have",
        Use::Try => "Press E to try it out",
    }
}

impl PlayServer {
    /// What a player could use: what is nearest before them.
    fn usable_by(&self, player: &Player, before: Before) -> Option<Usable> {
        if self.town.goods.rules.uses < 0.5
            || !Self::has_hands_free(player)
            || player.character.mode != Mode::OnFoot
        {
            return None;
        }
        let frame = LocalFrame::at(player.place);
        let ahead = ow_character::heading_vector(player.looks_rad);
        let spots: Vec<(f64, DVec3)> = (before.ahead_m())
            .map(|ahead_m| {
                let at = frame.to_world(ahead * ahead_m + DVec3::Y * AT_M);
                (ahead_m, at)
            })
            .collect();
        let here = frame.origin;
        let indoors = self.town.goods.furniture();
        let outdoors = self.damage.outdoors();
        let outdoors =
            outdoors.map(|(_, kind, foot, heading_rad)| (kind.model(), foot, heading_rad));
        let near = indoors
            .chain(outdoors)
            .filter(|(_, foot, _)| foot.distance(here) < FOOT_WITHIN_M)
            .filter_map(|(prop, foot, heading_rad)| {
                let of = use_of(prop)?;
                let size = prop.size_m();
                let level = Self::person_transform(Geodetic::from_ecef(foot), heading_rad);
                let middle = foot + frame.up * (f64::from(size.y) * 0.5);
                let lies = Transform::from_translation(middle).with_rotation(level.rotation);
                // What is low is looked down on.
                let low = frame.up * (AT_M - f64::from(size.y) * 0.5).max(0.0);
                let (ahead_m, away_m) = (spots.iter())
                    .map(|(ahead_m, at)| (*ahead_m, from_box_m(*at - low, &lies, size).0))
                    .find(|(_, away_m)| *away_m < before.within_m())?;
                let found = Usable {
                    of,
                    prop,
                    foot,
                    heading_rad,
                };
                Some((ahead_m + away_m, found))
            });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, it)| it)
    }

    /// What the use control would do with what stands before a player.
    pub(super) fn usable_prompt(&self, player: &Player, before: Before) -> Option<String> {
        let usable = self.usable_by(player, before)?;
        if usable.of.needs_power() && !self.has_power_at(player.place) {
            return Some("It is dark: there is no power".to_owned());
        }
        if usable.of.needs_water() && !self.has_water_at(player.place) {
            return Some("It is dry: there is no water".to_owned());
        }
        Some(offer(usable.of).to_owned())
    }

    /// What those words are about.
    pub(super) fn usable_sight(&self, player: &Player, before: Before) -> Option<Sight> {
        let usable = self.usable_by(player, before)?;
        let size = usable.prop.size_m();
        let size_m = (f64::from(size.x), f64::from(size.y), f64::from(size.z));
        let foot = Geodetic::from_ecef(usable.foot);
        Some(Sight::spot(foot, usable.heading_rad, size_m))
    }

    /// Has a player use what stands before them. Returns whether the press was used up.
    pub(super) fn use_thing(
        &mut self,
        peer: PeerId,
        before: Before,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(usable) = self.usable_by(player, before) else {
            return false;
        };
        let now = context.clock.simulated_seconds();
        let of = usable.of;
        let works = (!of.needs_power() || self.has_power_at(player.place))
            && (!of.needs_water() || self.has_water_at(player.place));
        if !works || now < player.uses_from_s {
            return true;
        }
        let noise = match of {
            Use::Drink | Use::Wash => NoiseKind::Pours,
            Use::Eat => NoiseKind::Crunch,
            Use::Snack => NoiseKind::Clank,
            Use::Play => NoiseKind::PianoBars,
            Use::Ring => NoiseKind::PrizeBell,
            Use::Train => NoiseKind::Ratchet,
            Use::Bounce => NoiseKind::SpringsLand,
            Use::Read | Use::Weigh => NoiseKind::Picks,
            Use::Warm => NoiseKind::Charges,
            Use::Bank => NoiseKind::Beep,
            Use::Try => NoiseKind::Buzz,
        };
        let energy_j = if of == Use::Bounce { SPRINGS_J } else { 0.0 };
        let at = usable.foot + LocalFrame::at_ecef(usable.foot).up;
        let said = self.what_comes_of(peer, usable);
        self.noise.make(noise, at, energy_j);
        if let Some(player) = self.players.get_mut(&peer) {
            player.uses_from_s = now + AGAIN_AFTER_S;
            if !said.is_empty() {
                player.said = Some((said, now + TOLD_FOR_S));
            }
        }
        self.use_watch.used += 1;
        self.use_watch.last = Some(of);
        let name = usable.prop.word().replace('-', " ");
        let line = format!("a player used something that stands about: {name}");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }

    /// Does what using something does. Returns what to say about it.
    fn what_comes_of(&mut self, peer: PeerId, usable: Usable) -> String {
        if usable.of == Use::Drink {
            self.drinks_up(peer);
            return "That was good.".to_owned();
        }
        let wash_off = (usable.of == Use::Wash).then(|| self.washes_off_skunk(peer));
        let fact = (usable.of == Use::Read).then(|| {
            let questions = &self.config.lore.questions;
            let number = self.use_watch.used as usize + usable.foot.x.abs() as usize;
            let question = questions.get(number % questions.len().max(1))?;
            Some(question.fact.clone())
        });
        let full = self.character_rules;
        let (catalogue, turn) = (&self.town.catalogue, self.use_watch.used as usize);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let character = &mut player.character;
        match usable.of {
            Use::Drink => String::new(),
            Use::Eat => {
                character.health = (character.health + full.health * EATEN_HEALS).min(full.health);
                "That tasted good.".to_owned()
            }
            Use::Snack => {
                let item = SNACKS.get(turn % SNACKS.len());
                let Some(item) = item.and_then(|prop| catalogue.good(*prop)) else {
                    return String::new();
                };
                let price = money_text(item.price_cents);
                if player.inventory.money_cents < item.price_cents {
                    return format!("It is {price} and you are short.");
                }
                if player.inventory.add(&item.id, 1, catalogue).is_err() {
                    return "You carry too much already.".to_owned();
                }
                let _ = player.inventory.pay(item.price_cents);
                format!("Out comes: {}, {price}.", item.name)
            }
            Use::Play => "You play a few bars.".to_owned(),
            Use::Ring => String::new(),
            Use::Train => {
                if character.stamina_s < SET_TAKES_S {
                    return "You are out of breath. Take a rest.".to_owned();
                }
                character.stamina_s -= SET_TAKES_S;
                player.warmth.body_c += SET_WARMS_C;
                "One set done.".to_owned()
            }
            Use::Bounce => {
                let to = LocalFrame::at(player.place).to_local(usable.foot);
                let level = DVec3::new(to.x, 0.0, to.z);
                let along_m_s = level.length().min(BOUNCES_ALONG_M_S);
                character.velocity =
                    level.normalize_or(DVec3::ZERO) * along_m_s + DVec3::Y * BOUNCES_M_S;
                character.mode = Mode::Falling;
                String::new()
            }
            Use::Read => fact
                .flatten()
                .unwrap_or_else(|| "It is an old one.".to_owned()),
            Use::Wash => {
                player.painted = None;
                if wash_off == Some(true) {
                    "The smell of skunk is gone.".to_owned()
                } else {
                    "You are clean again.".to_owned()
                }
            }
            Use::Warm => {
                player.warmth.soaked = 0.0;
                player.warmth.body_c = player.warmth.body_c.max(AT_EASE_C);
                "You are warm and dry.".to_owned()
            }
            Use::Weigh => {
                let all_kg = SOMEBODY_KG + player.inventory.mass_kg(catalogue);
                format!("You weigh {all_kg:.1} kg with what you carry.")
            }
            Use::Bank => {
                let money = money_text(player.inventory.money_cents);
                format!("You have {money}.")
            }
            Use::Try => "It still works.".to_owned(),
        }
    }

    /// Tells checks and tools what of the halls near the players can be used.
    pub(super) fn watch_uses(&mut self, context: &mut ServerContext<'_>) {
        let near = self.town.goods.furniture().filter_map(|(prop, foot, _)| {
            let of = use_of(prop)?;
            Some((Geodetic::from_ecef(foot), of))
        });
        self.use_watch.near = near.collect();
        context.world.insert_resource(self.use_watch.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_inventory::Catalogue;
    use std::collections::BTreeSet;

    #[test]
    fn every_use_is_offered_in_its_own_words_and_every_snack_can_be_eaten() {
        let words: BTreeSet<&str> = Use::ALL.into_iter().map(offer).collect();
        assert_eq!(words.len(), Use::ALL.len());
        let catalogue = Catalogue::built_in();
        for snack in SNACKS {
            let item = catalogue.good(snack).unwrap();
            assert!(item.price_cents > 0 && item.effect.is_used_up(), "{item:?}");
        }
    }
}
