//! What players do with pets: make friends with a stray, win a cat with a treat, let one out
//! that they have adopted, stroke, feed and name their own, tell them to stay or to come, call
//! them from far off, and find them another home.

use super::{PetUnit, TOLD_FOR_S};
use crate::ServerContext;
use crate::play::server::offered::Sight;
use crate::play::server::town::Panel;
use crate::play::server::{PlayServer, Player};
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::{Companion, Effect};
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use ow_wildlife::{Pet, PetKind, PetMood};

/// How much higher or lower a pet may be than who reaches for it, in metres.
const REACH_HEIGHT_M: f64 = 2.0;
/// How much farther off a pet may go before what is done with it is over, in metres.
const LEAVES_M: f64 = 2.5;
/// Nearer than this a pet is on somebody rather than before them, in metres.
const AT_THEM_M: f64 = 0.4;
/// A pet counts as so many times as far off as it is, less the cosine of how far aside of the
/// way a player looks it is.
const BEHIND_COUNTS: f64 = 1.05;
/// A pet is before a player when that cosine is more than this.
const BEFORE_THEM: f64 = 0.7;
/// How well a cat knows whoever has won it, and any animal whoever has adopted it, 0 to 1.
const TRUSTS_AT_FIRST: f64 = 0.25;
/// How far ahead of a player an animal gets out of its carrier, in metres.
const LET_OUT_M: f64 = 1.3;
/// Mixed in to draw which animal is in a carrier.
const CARRIER_SALT: u64 = 0x7065_7473;

/// What a player has open of one of their pets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::server) struct AtPet {
    /// Which pet.
    id: u32,
    /// Whether they have asked to give it away and are to say so again.
    gives_away: bool,
}

/// How far a place is from another over the ground, if it is about as high, in metres.
fn reach_m(from: Geodetic, to: Geodetic) -> Option<f64> {
    let to = LocalFrame::at(from).to_local(to.to_ecef());
    (to.y.abs() <= REACH_HEIGHT_M).then(|| to.x.hypot(to.z))
}

impl PetUnit {
    /// Whether it is there to be reached.
    fn is_there(&self) -> bool {
        self.shown && self.down.is_none() && self.pet.mood != PetMood::Riding
    }

    /// What it does when somebody is kind to it.
    fn likes_it(&self) -> String {
        let name = self.name();
        match self.kind {
            PetKind::Dog => format!("{name} wags its tail."),
            PetKind::Cat => format!("{name} purrs."),
            PetKind::Rabbit => format!("{name} closes its eyes."),
            PetKind::Parrot => format!("{name} nods its head."),
        }
    }
}

impl PlayServer {
    /// Lets those near hear that a pet of a kind is stroked, at a place in Earth-centred
    /// metres: a cat purrs, and the others say nothing.
    fn is_heard_to_like_it(&mut self, kind: PetKind, at: DVec3) {
        if kind == PetKind::Cat {
            self.noise.make(NoiseKind::Purr, at, 0.0);
        }
    }

    /// The pet in reach of a player that they mean, and how far off the way they look it is, as
    /// a cosine: the nearest, but one before them rather than one at their back. One on their
    /// shoulder is before nobody.
    fn pet_near(
        &self,
        player: &Player,
        is_meant: impl Fn(&PetUnit) -> bool,
    ) -> Option<(&PetUnit, f64)> {
        let frame = LocalFrame::at(player.place);
        let looks = ow_character::heading_vector(player.looks_rad);
        let in_reach = self.pets.units.iter().filter_map(|unit| {
            let away_m = reach_m(unit.place, player.place)?;
            if !unit.is_there() || !is_meant(unit) || away_m > self.pets.dog_rules.reach_m {
                return None;
            }
            let to = frame.to_local(unit.place.to_ecef());
            let before = if away_m > AT_THEM_M {
                (to.x * looks.x + to.z * looks.z) / away_m
            } else {
                0.0
            };
            Some((away_m.max(1.0) * (BEHIND_COUNTS - before), (unit, before)))
        });
        let meant = in_reach.min_by(|a, b| a.0.total_cmp(&b.0));
        meant.map(|(_, unit)| unit)
    }

    /// How many pets a player has.
    fn pets_of(&self, peer: PeerId) -> usize {
        let theirs = self.pets.units.iter();
        theirs.filter(|unit| unit.owner == Some(peer)).count()
    }

    fn may_have_another(&self, peer: PeerId) -> bool {
        (self.pets_of(peer) as f64) < self.pets.rules.most
    }

    /// The item a player carries that is food for a pet.
    fn treat_of(&self, peer: PeerId) -> Option<String> {
        let player = self.players.get(&peer)?;
        self.treat_in(&player.inventory).map(str::to_owned)
    }

    fn treat_in<'a>(&self, inventory: &'a ow_inventory::Inventory) -> Option<&'a str> {
        let mut stacks = inventory.stacks().iter();
        let treat = stacks.find(|stack| {
            let item = self.town.catalogue.get(&stack.item);
            item.is_some_and(|item| item.effect == Effect::Treat)
        });
        treat.map(|stack| stack.item.as_str())
    }

    /// Whether a player carries something a cat would come for.
    pub(in crate::play::server) fn smells_of_treats(&self, player: &Player) -> bool {
        self.treat_in(&player.inventory).is_some()
    }

    /// What the use control would do with a pet that is not a player's own, or a cat of the
    /// town, if one is in reach.
    pub(in crate::play::server) fn pet_prompt(
        &self,
        player: &Player,
        peer: PeerId,
    ) -> Option<String> {
        if let Some((unit, _)) = self.pet_near(player, |unit| unit.owner != Some(peer)) {
            return match (unit.owner, unit.pet.mood) {
                (_, PetMood::Cowering | PetMood::Fetching | PetMood::Bringing) => None,
                (None, PetMood::Stray) => Some(format!(
                    "Press E to make friends with the {}",
                    unit.kind.word()
                )),
                (Some(_), _) => Some(format!("Press E to stroke {}", unit.name())),
                (None, _) => None,
            };
        }
        let reach_m = self.pets.dog_rules.reach_m;
        self.wildlife.cat_near(player.place, reach_m)?;
        Some(if self.treat_of(peer).is_some() {
            "Press E to give the cat a treat".to_owned()
        } else {
            "A cat. It may be yours for a pet treat.".to_owned()
        })
    }

    /// The same for a player's own pets: any in reach, or only one they look at.
    pub(in crate::play::server) fn own_pet_prompt(
        &self,
        player: &Player,
        peer: PeerId,
        looks_at_it: bool,
    ) -> Option<String> {
        let (unit, before) = self.own_pet_near(player, peer)?;
        let is_told = self.can_pet(peer) && (!looks_at_it || before > BEFORE_THEM);
        is_told.then(|| format!("Press E to see to {}", unit.name()))
    }

    /// The pet beside a player, one of their own or another.
    pub(in crate::play::server) fn pet_sight(
        &self,
        player: &Player,
        peer: PeerId,
        is_own: bool,
    ) -> Option<Sight> {
        let is_meant = |unit: &PetUnit| (unit.owner == Some(peer)) == is_own;
        let (unit, _) = self.pet_near(player, is_meant)?;
        unit.sight()
    }

    fn own_pet_near(&self, player: &Player, peer: PeerId) -> Option<(&PetUnit, f64)> {
        self.pet_near(player, |unit| {
            let is_busy = matches!(
                unit.pet.mood,
                PetMood::Cowering | PetMood::Fetching | PetMood::Bringing
            );
            unit.owner == Some(peer) && !is_busy
        })
    }

    /// Opens what a player can do with the one of their own pets that they mean.
    pub(in crate::play::server) fn use_own_pet(&mut self, peer: PeerId) {
        if !self.can_pet(peer) {
            return;
        }
        let player = self.players.get(&peer);
        let near = player.and_then(|player| self.own_pet_near(player, peer));
        let Some(id) = near.map(|(unit, _)| unit.id) else {
            return;
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Pet {
                pet: AtPet {
                    id,
                    gives_away: false,
                },
                said: String::new(),
            };
        }
    }

    /// Whether a player has their hands free for an animal.
    fn can_pet(&self, peer: PeerId) -> bool {
        self.players.get(&peer).is_some_and(|player| {
            player.driving.is_none()
                && player.riding.is_none()
                && player.air.is_none()
                && player.character.mode == Mode::OnFoot
                && player.character.is_alive()
                && !player.composure.is_down()
        })
    }

    /// Acts on the use control for a pet that is not the player's own or a cat of the town. Returns true when it did
    /// something.
    pub(in crate::play::server) fn use_pet(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if !self.can_pet(peer) {
            return false;
        }
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let place = player.place;
        if self.pet_prompt(player, peer).is_none() {
            return false;
        }
        let near = self.pet_near(player, |unit| unit.owner != Some(peer));
        let Some((id, owner)) = near.map(|(unit, _)| (unit.id, unit.owner)) else {
            return self.win_cat(peer, place, context);
        };
        let said = match owner {
            None => {
                if !self.may_have_another(peer) {
                    "You have as many pets as you can look after.".to_owned()
                } else {
                    let whose = self.kept_under(peer, context);
                    let Some(unit) = self.pet_mut(id) else {
                        return false;
                    };
                    if !unit.pet.befriend() {
                        return false;
                    }
                    unit.owner = Some(peer);
                    unit.whose = whose;
                    unit.pet.trust = 1.0;
                    let (kind, name) = (unit.kind.word(), unit.name());
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("a player made friends with a {kind}, {name}"),
                    );
                    format!("The {kind} is yours. Its name is {name}.")
                }
            }
            Some(_) => {
                let Some(unit) = self.pet_mut(id) else {
                    return false;
                };
                let (likes, kind, at) = (unit.likes_it(), unit.kind, unit.place.to_ecef());
                self.is_heard_to_like_it(kind, at);
                likes
            }
        };
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, until));
        }
        true
    }

    fn pet_mut(&mut self, id: u32) -> Option<&mut PetUnit> {
        self.pets.units.iter_mut().find(|unit| unit.id == id)
    }

    /// A player gives the cat of the town that is in reach a treat, and it goes with them.
    fn win_cat(&mut self, peer: PeerId, place: Geodetic, context: &mut ServerContext<'_>) -> bool {
        let Some(treat) = self.treat_of(peer) else {
            return false;
        };
        let said = if self.may_have_another(peer) {
            let reach_m = self.pets.dog_rules.reach_m;
            let Some((at, heading_rad, color)) = self.wildlife.take_cat(
                place,
                reach_m,
                context.ports.physics.as_mut(),
                context.world,
            ) else {
                return false;
            };
            if let Some(player) = self.players.get_mut(&peer) {
                let _ = player.inventory.remove(&treat, 1);
            }
            self.noise.make(NoiseKind::Crunch, at.to_ecef(), 0.0);
            let kind = PetKind::Cat;
            let name = self.comes_to(
                peer,
                (kind, kind.coat_like(color)),
                (at, heading_rad),
                context,
            );
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player won a cat with a treat, {name}"),
            );
            format!("The cat eats it and rubs against your legs. It is yours: {name}.")
        } else {
            "You have as many pets as you can look after.".to_owned()
        };
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, until));
        }
        true
    }

    /// An animal is a player's from now on. Returns what it is called: none of the names of
    /// the others of its kind, if there is one left.
    fn comes_to(
        &mut self,
        peer: PeerId,
        (kind, coat): (PetKind, u8),
        (place, heading_rad): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        let whose = self.kept_under(peer, context);
        let name = self.free_name(peer, kind, coat);
        let mut pet = Pet::stray(heading_rad);
        pet.befriend();
        pet.trust = if kind == PetKind::Dog {
            1.0
        } else {
            TRUSTS_AT_FIRST
        };
        let unit = self.pets.put_out((kind, coat, name), pet, place, context);
        unit.owner = Some(peer);
        unit.whose = whose;
        unit.name()
    }

    /// The first of the names of a kind from a number on that none of a player's pets has.
    fn free_name(&self, peer: PeerId, kind: PetKind, from: u8) -> u8 {
        let count = kind.names().len() as u8;
        let is_taken = |name: u8| {
            let mut theirs = self.pets.units.iter();
            theirs.any(|unit| unit.owner == Some(peer) && unit.name() == kind.name(name))
        };
        (0..count)
            .map(|step| from.wrapping_add(step) % count.max(1))
            .find(|name| !is_taken(*name))
            .unwrap_or(from % count.max(1))
    }

    /// A player opens a carrier they have adopted an animal in. Returns what to say about it.
    pub(in crate::play::server) fn let_out(
        &mut self,
        peer: PeerId,
        item: &str,
        animal: Companion,
        context: &mut ServerContext<'_>,
    ) -> String {
        if !self.can_pet(peer) {
            return "Let it out when you stand on your own two feet.".to_owned();
        }
        if !self.may_have_another(peer) {
            return "You have as many pets as you can look after.".to_owned();
        }
        let kind = match animal {
            Companion::Dog => PetKind::Dog,
            Companion::Cat => PetKind::Cat,
            Companion::Rabbit => PetKind::Rabbit,
            Companion::Parrot => PetKind::Parrot,
        };
        let sea_m = self.config.ocean.level_m();
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let ahead = ow_character::heading_vector(player.character.facing_rad) * LET_OUT_M;
        let frame = LocalFrame::at(player.place);
        let at = self.on_the_ground(frame.to_world(ahead), player.place.height_m);
        // On a ledge or by a wall it gets out where the player stands.
        let is_level = (at.height_m - player.place.height_m).abs() < 1.0 && at.height_m > sea_m;
        let body = player.body;
        let wall = super::in_its_way(
            context.ports.physics.as_ref(),
            frame.to_world(DVec3::Y * super::KEEPS_OFF_M),
            frame.direction_to_world(ahead).as_vec3() * (1.0 / LET_OUT_M as f32),
            LET_OUT_M,
            ow_math::Vec3::splat(0.4),
            body,
        );
        let place = if is_level && wall.is_none() {
            at
        } else {
            player.place
        };
        // It turns round to them.
        let heading_rad = player.character.facing_rad + std::f64::consts::PI;
        if let Some(player) = self.players.get_mut(&peer) {
            let _ = player.inventory.remove(item, 1);
        }
        let drawn = context.clock.tick().0 ^ u64::from(self.pets.next_id) << 32 ^ CARRIER_SALT;
        let coat = SeededRng::new(drawn).index(kind.coats().len()) as u8;
        let name = self.comes_to(peer, (kind, coat), (place, heading_rad), context);
        let word = kind.word();
        let line = format!("a player adopted a {word}, {name}");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        format!("The {word} is yours. Its name is {name}.")
    }

    /// A player gives a treat to whichever animal is in reach. Returns what to say about it.
    pub(in crate::play::server) fn give_treat(
        &mut self,
        peer: PeerId,
        item: &str,
        context: &mut ServerContext<'_>,
    ) -> String {
        let nobody = "There is no animal here to give it to.".to_owned();
        let Some(player) = self.players.get(&peer) else {
            return nobody;
        };
        let place = player.place;
        if let Some(id) = self
            .pet_near(player, |unit| unit.owner.is_some())
            .map(|(unit, _)| unit.id)
        {
            return self.feeds(peer, id, item, context);
        }
        if !self.can_pet(peer) || !self.win_cat(peer, place, context) {
            return nobody;
        }
        let player = self.players.get_mut(&peer);
        let said = player.and_then(|player| player.said.take());
        said.map_or(nobody, |(said, _)| said)
    }

    /// A pet eats a treat from a player's hand.
    fn feeds(
        &mut self,
        peer: PeerId,
        id: u32,
        item: &str,
        context: &mut ServerContext<'_>,
    ) -> String {
        let by = self.pets.rules.trust_a_treat;
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let left = player.inventory.count(item);
        if left == 0 || player.inventory.remove(item, 1).is_err() {
            return "You have no pet treats. Groceries and general stores sell them.".to_owned();
        }
        let Some(unit) = self.pets.units.iter_mut().find(|unit| unit.id == id) else {
            return String::new();
        };
        if unit.owner == Some(peer) {
            unit.pet.is_petted(by);
        }
        let at = unit.place.to_ecef();
        self.noise.make(NoiseKind::Crunch, at, 0.0);
        let line = format!("a player gave the {} a treat", unit.kind.word());
        context.ports.telemetry.log(Severity::Info, "play", &line);
        format!("{} eats it out of your hand.", unit.name())
    }

    /// A player blows a whistle for their pets. Returns what to say about it.
    pub(in crate::play::server) fn whistle(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> String {
        if let Some(player) = self.players.get(&peer) {
            let at = player.place.to_ecef();
            self.noise.make(NoiseKind::Whistle, at, 0.0);
        }
        let come = self.call_all(peer);
        let line = format!("a player whistled for their pets, and {come} heed it");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        if come == 0 {
            "You whistle, and nobody comes.".to_owned()
        } else {
            "You whistle, and your pets come.".to_owned()
        }
    }

    /// Has all of a player's pets come. Returns how many do.
    fn call_all(&mut self, peer: PeerId) -> usize {
        let (dog, rules) = (self.pets.dog_rules, self.pets.rules);
        let units = self.pets.units.iter_mut();
        units
            .filter(|unit| unit.owner == Some(peer))
            .map(|unit| unit.pet.is_called(&unit.kind.habits(&dog, &rules)))
            .filter(|comes| *comes)
            .count()
    }

    /// Whether a pet a player sees to is still there.
    pub(in crate::play::server) fn is_at_pet(
        pets: &super::Pets,
        (peer, place): (PeerId, Geodetic),
        at: AtPet,
    ) -> bool {
        let mut units = pets.units.iter();
        units.any(|unit| {
            unit.id == at.id
                && unit.owner == Some(peer)
                && unit.is_there()
                && reach_m(unit.place, place)
                    .is_some_and(|away_m| away_m <= pets.dog_rules.reach_m + LEAVES_M)
        })
    }

    /// The lines of what a player can do with one of their pets.
    pub(in crate::play::server) fn pet_lines(
        &self,
        player: &Player,
        at: AtPet,
        said: &str,
    ) -> Vec<String> {
        let Some(unit) = self.pets.units.iter().find(|unit| unit.id == at.id) else {
            return Vec::new();
        };
        let name = unit.name();
        let knows = match unit.pet.trust {
            trust if trust < 0.5 => "It is still a little shy.",
            trust if trust < 1.0 => "It is getting to know you.",
            _ => "It trusts you.",
        };
        let treats = self
            .treat_in(&player.inventory)
            .map_or(0, |item| player.inventory.count(item));
        vec![
            format!("{name}, your {}", unit.kind.word()),
            if said.is_empty() { knows } else { said }.to_owned(),
            if unit.pet.mood == PetMood::Staying {
                "1 Come along"
            } else {
                "1 Stay here"
            }
            .to_owned(),
            "2 Stroke it".to_owned(),
            format!("3 Give it a treat ({treats} left)"),
            "4 Give it another name".to_owned(),
            "5 Call all my pets".to_owned(),
            if at.gives_away {
                "6 Yes, give it away"
            } else {
                "6 Find it another home"
            }
            .to_owned(),
            "0 Leave".to_owned(),
        ]
    }

    /// Acts on a line chosen for one of a player's pets.
    pub(in crate::play::server) fn choose_for_pet(
        &mut self,
        peer: PeerId,
        at: AtPet,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let now = context.clock.simulated_seconds();
        let id = at.id;
        let rules = self.pets.rules;
        let Some(unit) = self.pet_mut(id).filter(|unit| unit.owner == Some(peer)) else {
            return;
        };
        let name = unit.name();
        let mut next = AtPet {
            id,
            gives_away: false,
        };
        let said = match line {
            0 => {
                let said = match unit.pet.speak_to() {
                    Some(PetMood::Staying) => format!("{name} stays."),
                    Some(_) => format!("{name} comes."),
                    None => format!("{name} does not listen now."),
                };
                // That is all there is to say, and the player has their hands free again.
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Closed;
                    player.said = Some((said, now + TOLD_FOR_S));
                }
                return;
            }
            1 => {
                let by = if now >= unit.strokes_from_s {
                    unit.strokes_from_s = now + rules.strokes_every_s.max(0.0);
                    rules.trust_a_stroke
                } else {
                    0.0
                };
                unit.pet.is_petted(by);
                let line = format!("a player stroked the {}", unit.kind.word());
                context.ports.telemetry.log(Severity::Info, "play", &line);
                let (likes, kind, at) = (unit.likes_it(), unit.kind, unit.place.to_ecef());
                self.is_heard_to_like_it(kind, at);
                likes
            }
            2 => {
                let treat = self.treat_of(peer).unwrap_or_default();
                self.feeds(peer, id, &treat, context)
            }
            3 => {
                let (kind, was) = (unit.kind, unit.name);
                let name = self.free_name(peer, kind, was.wrapping_add(1));
                let Some(unit) = self.pet_mut(id) else {
                    return;
                };
                unit.name = name;
                format!("Its name is {} now.", unit.name())
            }
            4 => {
                self.call_all(peer);
                "They come.".to_owned()
            }
            5 if !at.gives_away => {
                next.gives_away = true;
                format!("Do you want to give {name} away for good?")
            }
            5 => {
                self.gives_away(peer, id, context);
                return;
            }
            _ => return,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Pet { pet: next, said };
        }
    }

    /// A pet goes to somebody else, and is gone.
    /// Has all animals of a player go to somebody else.
    pub(in crate::play::server) fn pets_go(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) {
        self.pets.units.retain(|unit| {
            let stays = unit.owner != Some(peer);
            if !stays {
                context.world.despawn(unit.entity);
            }
            stays
        });
    }

    fn gives_away(&mut self, peer: PeerId, id: u32, context: &mut ServerContext<'_>) {
        let Some(index) = self.pets.units.iter().position(|unit| unit.id == id) else {
            return;
        };
        let unit = self.pets.units.remove(index);
        context.world.despawn(unit.entity);
        let line = format!("a player gave the {} away", unit.kind.word());
        context.ports.telemetry.log(Severity::Info, "play", &line);
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
            let said = format!("{} goes to a good home.", unit.name());
            player.said = Some((said, until));
        }
    }
}
