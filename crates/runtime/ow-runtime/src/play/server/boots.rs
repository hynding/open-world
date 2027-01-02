//! What players put into the boots of cars, and take out of them again.
//!
//! Whoever stands by a car with their bag open turns the list on from using and putting down to
//! the boot of that car. What lies there goes where the car goes, is kept with it, and is found
//! by the police when they look through it.

use super::town::{BagUse, Panel};
use super::{CAR_REACH_M, PlayServer, Player};
use crate::ServerContext;
use ow_inventory::Inventory;
use ow_port_net::PeerId;
use ow_session::KeptThing;

/// What lies in a boot, as it is kept.
pub(super) fn kept_boot(boot: &Inventory) -> Vec<KeptThing> {
    let things = boot.everything().into_iter();
    things
        .map(|(item, count)| KeptThing {
            stolen: boot.stolen(&item),
            item,
            count,
        })
        .collect()
}

impl PlayServer {
    /// An empty boot for a kind of car.
    pub(super) fn empty_boot(&self, kind: ow_vehicles::CarKind) -> Inventory {
        Inventory::new(0, self.garage.boot.holds_kg(kind))
    }

    /// Has a car hold what was kept of its boot.
    pub(super) fn fill_boot(&mut self, index: usize, kept: &[KeptThing]) {
        let Some(unit) = self.cars.get_mut(index) else {
            return;
        };
        let holds_kg = unit.boot.capacity_kg;
        // It may hold more than the rules of this world let anybody put there.
        unit.boot = Inventory::new(0, f64::INFINITY);
        let things = kept.iter().map(|thing| (thing.item.as_str(), thing.count));
        unit.boot.bring(things, &self.town.catalogue);
        for thing in kept {
            unit.boot.mark_stolen(&thing.item, thing.stolen);
        }
        unit.boot.capacity_kg = holds_kg;
    }

    /// The car whose boot a player on foot can reach, if it has one.
    pub(super) fn boot_near(&self, player: &Player) -> Option<usize> {
        if !player.is_on_own_feet() {
            return None;
        }
        let here = player.place.to_ecef();
        let near = (self.cars.iter().enumerate())
            .filter(|(_, unit)| !unit.gone && unit.driver.is_none())
            .filter(|(_, unit)| unit.boot.capacity_kg > 0.0 || !unit.boot.stacks().is_empty())
            .filter(|(_, unit)| !player.behind_walls.has(unit.net_id))
            .map(|(index, unit)| (unit.away_m(here), index));
        near.filter(|(away_m, _)| *away_m <= CAR_REACH_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }

    /// What the list of what a player carries is turned to after a use of it.
    pub(super) fn next_bag_use(&self, player: &Player, now: BagUse) -> BagUse {
        let car = self.boot_near(player).and_then(|car| self.cars.get(car));
        let has_things = car.is_some_and(|unit| !unit.boot.stacks().is_empty());
        match now {
            BagUse::Using => BagUse::PuttingDown,
            BagUse::PuttingDown if car.is_some() => BagUse::Stowing,
            BagUse::Stowing if has_things => BagUse::TakingOut,
            BagUse::PuttingDown | BagUse::Stowing | BagUse::TakingOut => BagUse::Using,
        }
    }

    /// The boot of the car a player stands by, for the list of what is in it.
    pub(super) fn boot_by(&self, player: &Player) -> Option<&Inventory> {
        let car = self.cars.get(self.boot_near(player)?)?;
        Some(&car.boot)
    }

    /// Puts the `chosen`th kind of thing a player carries into the boot they stand by, all there
    /// is of it, or takes the `chosen`th of what lies there out.
    pub(super) fn stow(
        &mut self,
        peer: PeerId,
        (chosen, page, how): (usize, usize, BagUse),
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Some(index) = self.boot_near(player) else {
            self.turns_bag(peer, BagUse::Using, 0, "You stand by no car.".to_owned());
            return;
        };
        let (Some(player), Some(unit)) = (self.players.get_mut(&peer), self.cars.get_mut(index))
        else {
            return;
        };
        let catalogue = &self.town.catalogue;
        let own = player.inventory.stacks().get(chosen);
        let lent = own.map_or(0, |stack| player.lent(&stack.item));
        let (from, to, is_in) = if how == BagUse::Stowing {
            (&mut player.inventory, &mut unit.boot, true)
        } else {
            (&mut unit.boot, &mut player.inventory, false)
        };
        let Some(stack) = from.stacks().get(chosen).cloned() else {
            return;
        };
        let (item, all) = (stack.item, stack.count);
        let count = if is_in { all.saturating_sub(lent) } else { all };
        // As many as there is room for.
        let mass_kg = catalogue.get(&item).map_or(0.0, |item| item.mass_kg);
        let room_kg = (to.capacity_kg - to.mass_kg(catalogue)).max(0.0);
        let fits = if mass_kg > 0.0 {
            ((room_kg + 1e-9) / mass_kg).floor().min(f64::from(count)) as u32
        } else {
            count
        };
        let is_goods = item == super::town::GOODS;
        let is_done = fits > 0 && !is_goods && from.hand_over(&item, fits, to, catalogue).is_ok();
        let left = from.stacks().len();
        let name = self.name_of(&item).to_owned();
        let name = if fits > 1 {
            format!("{name}, {fits} of them")
        } else {
            name
        };
        let said = match (is_done, is_in) {
            (true, true) => format!("In the boot now: {name}"),
            (true, false) => format!("You take this out: {name}"),
            (false, _) if count == 0 => super::practice::ONLY_LENT.to_owned(),
            (false, true) => "There is no room for it in the boot.".to_owned(),
            (false, false) => "You cannot carry any more.".to_owned(),
        };
        if is_done {
            let line = format!(
                "a player {} a boot: {name}",
                if is_in { "put into" } else { "took out of" }
            );
            let telemetry = &mut context.ports.telemetry;
            telemetry.log(ow_port_telemetry::Severity::Info, "play", &line);
        }
        let how = if left == 0 { BagUse::Using } else { how };
        let page = if page * super::town::PER_PAGE < left {
            page
        } else {
            0
        };
        self.turns_bag(peer, how, page, said);
    }

    fn turns_bag(&mut self, peer: PeerId, how: BagUse, page: usize, said: String) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Bag { said, page, how };
        }
    }

    /// Takes everything that is not theirs out of the bag of a player and out of the car they
    /// are in or stand by and drove last, as far as `within_m` metres off. Returns what it was
    /// and how many, and whether a car was looked through.
    pub(super) fn gives_up_stolen(
        &mut self,
        peer: PeerId,
        within_m: f64,
    ) -> (Vec<(String, u32)>, bool) {
        let Some(player) = self.players.get_mut(&peer) else {
            return (Vec::new(), false);
        };
        let mut found = player.inventory.give_up_stolen();
        let here = player.place.to_ecef();
        let (driving, drove) = (player.driving, player.phone.drove);
        let mut looked = false;
        for (index, unit) in self.cars.iter_mut().enumerate() {
            let is_near = Some(unit.net_id) == drove && unit.away_m(here) <= within_m;
            if unit.gone || !(driving == Some(index) || is_near) {
                continue;
            }
            looked |= !unit.boot.stacks().is_empty();
            found.extend(unit.boot.give_up_stolen());
        }
        (found, looked)
    }
}
