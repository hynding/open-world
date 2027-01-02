//! What is done to a car while it stands: mending, filling up, painting and
//! fitting better parts.

use super::craft::{Craft, CraftUnit, DISMOUNT_SPEED_M_S};
use super::parts::{in_words, show_parts};
use super::{CAR_COLOR, CAR_REACH_M, CarUnit, PlayServer, Player, is_within, opaque};
use crate::ServerContext;
use ow_built::Roof;
use ow_economy::ShopKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::{CarPart, Effect, Item};
use ow_math::{DVec3, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, CarFit, SavedCar};
use ow_vehicles::{
    Build, DirtRules, ElectricRules, Fixings, FuelRules, GroundRules, Held, Parts, TuneRules,
    car_part, has_flat_tyres, with_tyres_flat,
};

/// A car that stood higher over the ground than this was on a deck, in metres.
const ON_A_DECK_ABOVE_M: f64 = 1.5;
/// A car this near over the ground to another stood on its bed, in metres.
const ON_ANOTHER_M: f64 = 3.0;
/// What a garage asks for mending a car's flat tyres, in dollars.
const TYRES_DOLLARS: f64 = 80.0;
/// How long and how wide a car may be and be reached as a saloon is, in metres.
const LONG_SALOON_M: f64 = 5.0;
const WIDE_SALOON_M: f64 = 1.9;
/// A tank this full is not worth filling up, as a share.
const FULL_ENOUGH: f64 = 0.98;
/// What stands this near a player when the game is saved is kept with it, in metres.
pub(super) const THEIRS_WITHIN_M: f64 = 60.0;

/// Where a car stood when it was written down, as if on the ground.
fn stood_at(car: &SavedCar) -> Geodetic {
    Geodetic::new(car.latitude_rad, car.longitude_rad, 0.0)
}

/// The rules of what goes into a car.
#[derive(Default)]
pub(super) struct Garage {
    pub(super) fuel: FuelRules,
    pub(super) electric: ElectricRules,
    pub(super) dirt: DirtRules,
    /// How the washing of cars goes.
    pub(super) washes: super::washing::WashWatch,
    pub(super) tune: TuneRules,
    pub(super) ground: GroundRules,
    pub(super) boot: ow_vehicles::BootRules,
    /// How the charging of cars goes.
    pub(super) charging: super::charging::ChargingWatch,
}

impl CarUnit {
    /// How far off somebody at a place is, in metres, by the reach there is to a saloon: along
    /// a longer and beside a wider one they come as near its doors. It is out of all reach from
    /// a deck above it.
    pub(super) fn away_m(&self, here: DVec3) -> f64 {
        if !super::is_on_a_level(here, self.place.to_ecef()) {
            return f64::INFINITY;
        }
        let to = here - self.place.to_ecef();
        let frame = LocalFrame::at(self.place);
        let ahead = frame.direction_to_world(ow_character::heading_vector(self.heading_rad));
        let longer_m = ((self.made.length_m - LONG_SALOON_M) * 0.5).max(0.0);
        let along_m = to.dot(ahead);
        let nearer = ahead * along_m.clamp(-longer_m, longer_m);
        let wider_m = ((self.made.width_m - WIDE_SALOON_M) * 0.5).max(0.0);
        ((to - nearer).length() - wider_m).max(0.0)
    }

    /// Whether there is anything in the tank, or nothing needs to be.
    pub(super) fn has_fuel(&self, rules: &FuelRules) -> bool {
        self.fuel > 0.0 || !rules.is_burnt()
    }

    /// Takes what the engine burnt in `dt` seconds out of the tank, or what
    /// the motor drew out of the battery. Both last as many times shorter
    /// than in life.
    pub(super) fn burn(&mut self, dt: f64, garage: &Garage) {
        let power_w = f64::from(self.car.engine_power_w);
        let used = if self.electric {
            garage.electric.drawn(power_w, dt) * garage.fuel.burns.max(0.0)
        } else {
            garage.fuel.burnt_l(power_w, dt) / garage.fuel.tank()
        };
        if self.fuel > 0.0 {
            self.fuel = (self.fuel - used).clamp(0.0, 1.0);
        }
    }

    /// Whether there is nothing about it to mend.
    pub(super) fn is_sound(&self) -> bool {
        self.health >= 1.0 && !has_flat_tyres(self.stages) && self.fixings.parts() == Parts::WHOLE
    }

    /// What is kept of its tank and its parts.
    pub(super) fn fit(&self) -> CarFit {
        CarFit {
            fuel: self.fuel as f32,
            stages: self.stages,
            parts: self.fixings.parts(),
            dirt: self.dirt.clamp(0.0, 1.0) as f32,
        }
    }
}

impl PlayServer {
    /// A car as a save has it.
    pub(super) fn saved_car(&self, unit: &CarUnit) -> SavedCar {
        SavedCar {
            latitude_rad: unit.place.latitude_rad,
            longitude_rad: unit.place.longitude_rad,
            height_m: Some(unit.place.height_m - f64::from(unit.car.rest_height_m())),
            heading_rad: unit.heading_rad,
            health: unit.health.clamp(0.0, 1.0) as f32,
            look: Some(unit.look),
            fit: unit.fit(),
            boot: super::boots::kept_boot(&unit.boot),
        }
    }

    /// Stands the other cars of the save a session was carried on from, and those that were
    /// written down since, where they were left, once the ground there has come.
    pub(super) fn stand_cars_due(&mut self, context: &mut ServerContext<'_>) {
        // What stood on the bed of another car needs no deck of the map.
        let all: Vec<Geodetic> = (self.cars_due.iter()).map(stood_at).collect();
        let is_on_another = |car: &SavedCar| {
            let here = stood_at(car).to_ecef();
            let near = all
                .iter()
                .filter(|it| it.to_ecef().distance(here) < ON_ANOTHER_M);
            near.count() > 1
        };
        let (ready, due): (Vec<SavedCar>, Vec<SavedCar>) = std::mem::take(&mut self.cars_due)
            .into_iter()
            .partition(|car| {
                let (latitude_rad, longitude_rad) = (car.latitude_rad, car.longitude_rad);
                // One on a deck waits for the deck, which may reach there from the next tile.
                let stood_over_m = car
                    .height_m
                    .zip(self.ground.height_m(latitude_rad, longitude_rad))
                    .map_or(0.0, |(stood_m, ground_m)| stood_m - ground_m);
                let has_deck = stood_over_m < ON_A_DECK_ABOVE_M
                    || is_on_another(car)
                    || self.ground.has_town_around(latitude_rad, longitude_rad);
                has_deck
                    && self.is_come_by(latitude_rad, longitude_rad)
                    && self.ground.is_ready_at(latitude_rad, longitude_rad)
            });
        self.cars_due = due;
        let mut stood = Vec::with_capacity(ready.len());
        for car in ready {
            let made_rgb = car.look.map_or(CAR_COLOR, |look| opaque(look.made_rgb));
            let index = self.put_car(
                Geodetic::new(car.latitude_rad, car.longitude_rad, 0.0),
                car.height_m,
                car.heading_rad,
                f64::from(car.health),
                made_rgb,
                context,
            );
            let Some(index) = index else {
                self.cars_due.push(car);
                continue;
            };
            if let Some(look) = car.look {
                self.paint_car(index, look.now_rgb, context);
            }
            self.fit_car(index, car.fit);
            self.fill_boot(index, &car.boot);
            if let Some(unit) = self.cars.get_mut(index) {
                // It is somebody's, and is kept wherever it stands.
                unit.used_s = Some(0.0);
            }
            self.car_put_down_going(index, Vec3::ZERO);
            self.goes_when_left(index);
            stood.push(index);
        }
        if !stood.is_empty() {
            self.hitch_as_left(&stood, context);
        }
    }

    /// Gives a car the tank and the parts that were kept of it.
    pub(super) fn fit_car(&mut self, index: usize, fit: CarFit) {
        let garage = &self.garage;
        if let Some(unit) = self.cars.get_mut(index) {
            unit.fuel = f64::from(fit.fuel).clamp(0.0, 1.0);
            unit.dirt = f64::from(fit.dirt).clamp(0.0, 1.0);
            unit.stages = garage.tune.held_to(fit.stages);
            unit.car.rules = garage.tune.tuned(&unit.made, unit.stages);
            if fit.parts != unit.fixings.parts() && unit.kind.comes_apart() {
                unit.fixings = Fixings::new(Build::Car, unit.net_id.0, fit.parts);
                unit.car.parts = unit.fixings.parts();
            }
        }
    }

    /// Lets a car's tyres down, or has them mended.
    pub(super) fn set_tyres_flat(&mut self, index: usize, flat: bool) {
        if let Some(unit) = self.cars.get_mut(index) {
            unit.stages = with_tyres_flat(unit.stages, flat);
            unit.car.rules = self.garage.tune.tuned(&unit.made, unit.stages);
        }
    }

    /// Whether a car stands where it can be filled up and has room for it.
    pub(super) fn can_fill_up(&self, index: usize) -> bool {
        let Some(unit) = self.cars.get(index) else {
            return false;
        };
        let rules = &self.garage.fuel;
        if unit.charging.is_some() {
            return true;
        }
        if !rules.is_burnt() || unit.fuel >= FULL_ENOUGH {
            return false;
        }
        if unit.electric {
            return self.can_charge(unit);
        }
        self.town
            .has_shop_near(ShopKind::Fuel, unit.place, rules.pump_reach_m)
    }

    /// What is in a car's tank, in litres.
    fn litres_in(&self, unit: &CarUnit) -> f64 {
        unit.fuel * self.garage.fuel.tank()
    }

    /// What fuel costs now that usually costs so many cents: more when it is short.
    fn fuel_costs(&self, usual_cents: i64) -> i64 {
        (usual_cents as f64 * self.town.fuel_dearer()).round() as i64
    }

    /// The line that offers to fill or charge a car up, where that can be
    /// done.
    fn pump_line(&self, index: usize, money_cents: i64) -> Option<String> {
        let unit = self.cars.get(index).filter(|_| self.can_fill_up(index))?;
        if unit.electric {
            return Some(self.charging_line(unit));
        }
        if !self.has_power_at(unit.place) {
            return Some("The pumps are dead: there is no power".to_owned());
        }
        let price = self.fuel_costs(self.garage.fuel.filling_cents(self.litres_in(unit)));
        let cannot = if money_cents < price {
            " (you cannot pay)"
        } else {
            ""
        };
        Some(format!(
            "3 Fill it up, it is {:.0}% full: {}{cannot}",
            unit.fuel * 100.0,
            ow_inventory::money_text(price)
        ))
    }

    /// Fills a car up at a filling station, if the player can pay.
    fn fill_up(&mut self, peer: PeerId, index: usize, context: &mut ServerContext<'_>) {
        let Some(unit) = self.cars.get(index).filter(|_| self.can_fill_up(index)) else {
            return;
        };
        if unit.electric {
            self.plug_in_or_out(peer, index, context);
            return;
        }
        if !self.has_power_at(unit.place) {
            return;
        }
        let price = self.fuel_costs(self.garage.fuel.filling_cents(self.litres_in(unit)));
        let (Some(player), Some(unit)) = (self.players.get_mut(&peer), self.cars.get_mut(index))
        else {
            return;
        };
        if player.inventory.pay(price).is_err() {
            return;
        }
        unit.fuel = 1.0;
        let at = unit.place.to_ecef();
        self.hear_filling_up(at);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player paid {} to fill up a car",
                ow_inventory::money_text(price)
            ),
        );
    }

    /// Whether what a player rides or flies stands where it can be filled up
    /// and has room for it: by a filling station, an aircraft on a pad, or a boat at a pier.
    pub(super) fn can_fill_craft_up(&self, unit: &CraftUnit) -> bool {
        let rules = &self.garage.fuel;
        let is_full = unit.tank_l(rules).is_none() || unit.fuel >= FULL_ENOUGH;
        // What a fire took the tank of is mended first.
        let is_burnt = unit.painted.is_some() || self.is_craft_alight(unit);
        if is_full || is_burnt || !self.has_power_at(unit.place) {
            return false;
        }
        let flies = matches!(unit.craft, Craft::Plane { .. } | Craft::Helicopter { .. });
        self.town
            .has_shop_near(ShopKind::Fuel, unit.place, rules.pump_reach_m)
            || flies && self.pads.has_one_near(unit.place, rules.pad_reach_m)
            || matches!(unit.craft, Craft::Boat(_) | Craft::JetSki(_))
                && self
                    .ground
                    .built_tiles()
                    .flat_map(|tile| &tile.buildings)
                    .filter(|building| building.roof == Roof::Deck)
                    .any(|pier| is_within(unit.place, pier, rules.pier_reach_m))
    }

    /// What filling up a motorcycle, a boat or an aircraft costs now, in
    /// cents.
    pub(super) fn craft_filling_cents(&self, unit: &CraftUnit) -> i64 {
        let rules = &self.garage.fuel;
        self.fuel_costs(rules.price_cents(unit.tank_l(rules).unwrap_or(0.0) * (1.0 - unit.fuel)))
    }

    /// Acts on a line chosen with no panel open, once what a player sits on stands still and
    /// if they can pay: 2 mends it, and 3 fills it up at a pump.
    pub(super) fn choose_aboard(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let index = self.players.get(&peer).and_then(|player| player.riding);
        let Some((index, unit)) = index.and_then(|i| Some((i, self.crafts.get(i)?))) else {
            return;
        };
        let stands = unit.craft.velocity().length() <= DISMOUNT_SPEED_M_S;
        if line == 1 && stands {
            self.mend_craft(peer, index, context);
            return;
        }
        if line != 2 || !stands || !self.can_fill_craft_up(unit) {
            return;
        }
        let price = self.craft_filling_cents(unit);
        let (Some(player), Some(unit)) = (self.players.get_mut(&peer), self.crafts.get_mut(index))
        else {
            return;
        };
        if player.inventory.pay(price).is_err() {
            return;
        }
        unit.fuel = 1.0;
        let at = unit.place.to_ecef();
        self.hear_filling_up(at);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player paid {} to fill up what they ride",
                ow_inventory::money_text(price)
            ),
        );
    }

    /// The car a player with their hands free stands nearest and can reach.
    /// One parked at the kerb becomes a car like the player's own.
    fn car_at_hand(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> Option<usize> {
        let player = self
            .players
            .get(&peer)
            .filter(|player| Self::has_hands_free(player))?;
        let here = player.place.to_ecef();
        let own = self
            .cars
            .iter()
            .enumerate()
            .filter(|(_, unit)| !unit.gone && !player.behind_walls.has(unit.net_id))
            .map(|(index, unit)| (index, unit.away_m(here)))
            .filter(|(_, far)| *far <= CAR_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let parked = self
            .kerb
            .in_reach(here)
            .filter(|(key, _)| !player.behind_walls.has_parked(*key))
            .filter(|(_, far)| own.is_none_or(|(_, nearest)| *far < nearest));
        match parked {
            Some((key, _)) => self.wake(key, context),
            None => own.map(|(index, _)| index),
        }
    }

    /// Uses up one of an item, if the player has any.
    fn uses_up(&mut self, peer: PeerId, item: &Item) -> bool {
        self.players.get_mut(&peer).is_some_and(|player| {
            player
                .inventory
                .use_item(&item.id, &self.town.catalogue)
                .is_ok()
        })
    }

    /// What with a tank a player rides or flies, or the nearest
    /// that they stand by when no car is nearer.
    fn tank_at_hand(&self, player: &Player) -> Option<usize> {
        if player.riding.is_some() {
            return player.riding;
        }
        let rules = &self.garage.fuel;
        let here = player.place.to_ecef();
        let (index, far) = self
            .crafts
            .iter()
            .enumerate()
            .filter(|(_, unit)| unit.rider.is_none() && unit.tank_l(rules).is_some())
            .map(|(index, unit)| (index, unit.place.to_ecef().distance(here)))
            .filter(|(_, far)| *far <= CAR_REACH_M && Self::has_hands_free(player))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let own = self.cars.iter().filter(|unit| !unit.gone);
        let car_m = own
            .map(|unit| unit.place.to_ecef().distance(here))
            .chain(self.kerb.in_reach(here).map(|(_, far)| far))
            .fold(f64::INFINITY, f64::min);
        (far < car_m).then_some(index)
    }

    /// Pours a can of petrol into the motorcycle, boat or aircraft with a
    /// number.
    /// Returns what to say about it.
    fn pour_into_craft(&mut self, peer: PeerId, index: usize, item: &Item, litres: f64) -> String {
        let name = &item.name;
        let rules = self.garage.fuel;
        let unit = self.crafts.get(index);
        let Some(holds_l) = unit.and_then(|unit| unit.tank_l(&rules)) else {
            return format!("{name}: this burns no petrol.");
        };
        if unit.is_none_or(|unit| unit.fuel >= FULL_ENOUGH) {
            return format!("{name}: the tank is full already.");
        }
        if !self.uses_up(peer, item) {
            return format!("{name}: you have none.");
        }
        let Some(unit) = self.crafts.get_mut(index) else {
            return String::new();
        };
        unit.fuel = (unit.fuel + litres.max(0.0) / holds_l).min(1.0);
        let (share, at) = (unit.fuel, unit.place.to_ecef());
        self.hear_pouring(at);
        format!("{name}: poured in. The tank is {:.0}% full.", share * 100.0)
    }

    /// Pours a can of petrol into what a player rides, or the car, motorcycle
    /// or boat they stand by. Returns what to say about it.
    pub(super) fn pour_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        litres: f64,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let craft = self.players.get(&peer).and_then(|p| self.tank_at_hand(p));
        if let Some(index) = craft {
            return self.pour_into_craft(peer, index, item, litres);
        }
        let Some(index) = self.car_at_hand(peer, context) else {
            return format!("{name}: for anything with a tank. Stand by one with your hands free.");
        };
        let rules = self.garage.fuel;
        let unit = self.cars.get(index);
        if unit.is_some_and(|unit| unit.electric) {
            return format!(
                "{name}: this car is electric. It is charged at a street light with a box on its post."
            );
        }
        if unit.is_none_or(|unit| unit.fuel >= FULL_ENOUGH) {
            return format!("{name}: the tank is full already.");
        }
        if !self.uses_up(peer, item) {
            return format!("{name}: you have none.");
        }
        let Some(unit) = self.cars.get_mut(index) else {
            return String::new();
        };
        unit.fuel = (unit.fuel + litres.max(0.0) / rules.tank()).min(1.0);
        let (share, at) = (unit.fuel, unit.place.to_ecef());
        self.hear_pouring(at);
        format!("{name}: poured in. The tank is {:.0}% full.", share * 100.0)
    }

    /// Changes a wheel of the car a player stands by, which takes a jack and a spare wheel. It
    /// goes where one is missing, or else in place of flat tyres. Returns what to say about it.
    pub(super) fn change_wheel_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(index) = self.car_at_hand(peer, context) else {
            return format!("{name}: for changing a wheel. Stand by a car with your hands free.");
        };
        let Some(unit) = self.cars.get(index) else {
            return String::new();
        };
        let wheels = unit.fixings.parts().wheels();
        let missing = wheels.iter().position(|wheel| *wheel == Held::Off);
        let is_flat = has_flat_tyres(unit.stages);
        if missing.is_none() && !is_flat {
            return format!("{name}: all four wheels are sound.");
        }
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let carried = |effect: Effect| {
            let stacks = player.inventory.stacks().iter();
            let mut items = stacks.filter_map(|stack| self.town.catalogue.get(&stack.item));
            items.find(|item| item.effect == effect).cloned()
        };
        let Some(wheel) = carried(Effect::Wheel) else {
            return format!("{name}: you need a spare wheel too.");
        };
        if carried(Effect::Jack).is_none() {
            return format!("{name}: you need a car jack too.");
        }
        if let Some(player) = self.players.get_mut(&peer)
            && player.inventory.remove(&wheel.id, 1).is_err()
        {
            return format!("{name}: you have none.");
        }
        let mut fit = unit.fit();
        match missing {
            Some(place) => {
                fit.parts = fit.parts.with(car_part::WHEELS + place, Held::Fast);
            }
            None => fit.stages = with_tyres_flat(fit.stages, false),
        }
        self.fit_car(index, fit);
        if let Some(unit) = self.cars.get(index) {
            show_parts(context.world, unit.entity, fit.parts);
        }
        if let Some(at) = self.cars.get(index).map(|unit| unit.place.to_ecef()) {
            self.hear_wheel_changed(at);
        }
        let line = "a player changed a wheel of a car";
        context.ports.telemetry.log(Severity::Info, "play", line);
        "You jack the car up and put the spare wheel on.".to_owned()
    }

    /// Fits a better part to the car a player stands by. Returns what to say
    /// about it.
    pub(super) fn tune_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        part: CarPart,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(index) = self.car_at_hand(peer, context) else {
            return format!("{name}: for a car. Stand by one with your hands free.");
        };
        let Some(unit) = self.cars.get(index) else {
            return String::new();
        };
        let was_flat = part == CarPart::Tyres && has_flat_tyres(unit.stages);
        let mut fit = unit.fit();
        if was_flat {
            fit.stages = with_tyres_flat(fit.stages, false);
        }
        let most = self.garage.tune.most();
        let place = CarPart::ALL.iter().position(|other| *other == part);
        let Some(stage) = place.and_then(|place| fit.stages.get_mut(place)) else {
            return String::new();
        };
        if *stage >= most && !was_flat {
            return format!("{name}: the car's {} cannot be made better.", part.word());
        }
        // New tyres for flat ones will do at the last stage too.
        *stage = (*stage + 1).min(most);
        let now = *stage;
        if !self.uses_up(peer, item) {
            return format!("{name}: you have none.");
        }
        self.fit_car(index, fit);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player tuned a car's {} to stage {now} of {most}",
                part.word()
            ),
        );
        format!("{name}: fitted. Stage {now} of {most}.")
    }

    /// What mending a car would cost now, in cents.
    pub(super) fn mending_cents(&self, unit: &CarUnit) -> i64 {
        let tonnes = unit.made.mass_kg / 1_000.0;
        let tyres = if has_flat_tyres(unit.stages) {
            TYRES_DOLLARS
        } else {
            0.0
        };
        let body = self.damage.rules.repair_dollars_per_tonne * tonnes * (1.0 - unit.health);
        let parts = unit.fixings.new_parts_dollars(&self.gear.parts);
        ((body + tyres + parts) * 100.0).round().max(0.0) as i64
    }

    /// Acts on a choice made at a car: 1 gets in, 2 has it mended
    /// and 3 has it filled up.
    pub(super) fn choose_at_car(
        &mut self,
        peer: PeerId,
        index: usize,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        match line {
            0 => self.enter_car(peer, index, context),
            1 => {
                let Some(unit) = self.cars.get(index) else {
                    return;
                };
                // The fire would undo what was paid for.
                if self.car_fires.is_alight(unit.net_id) {
                    return;
                }
                let price = self.mending_cents(unit);
                let (Some(player), Some(unit)) =
                    (self.players.get_mut(&peer), self.cars.get_mut(index))
                else {
                    return;
                };
                if unit.mending || unit.is_sound() {
                    return;
                }
                if player.inventory.pay(price).is_ok() {
                    unit.mending = true;
                    self.car_fires.closes_tank(unit.net_id);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a player paid {} to have a car at {:.0}% mended",
                            ow_inventory::money_text(price),
                            unit.health * 100.0
                        ),
                    );
                }
            }
            2 => self.fill_up(peer, index, context),
            _ => {}
        }
    }

    /// The lines of the panel a player sees at a car.
    pub(super) fn car_panel_lines(&self, player: &Player, index: usize) -> Vec<String> {
        let Some(unit) = self.cars.get(index) else {
            return Vec::new();
        };
        let money = ow_inventory::money_text(player.inventory.money_cents);
        let price = self.mending_cents(unit);
        let state = if unit.health <= 0.0 {
            "The car is wrecked".to_owned()
        } else if has_flat_tyres(unit.stages) {
            "The car's tyres are flat".to_owned()
        } else {
            // Rounded down, so that it reads 100% only when it is whole.
            format!(
                "The car has {:.0}% of its strength",
                (unit.health * 100.0).floor()
            )
        };
        let mend = if self.car_fires.is_alight(unit.net_id) {
            "2 It is on fire: put it out before it is mended".to_owned()
        } else if unit.mending {
            "2 It is being mended: stand clear".to_owned()
        } else if unit.is_sound() {
            "2 It is as good as new".to_owned()
        } else if player.inventory.money_cents < price {
            format!(
                "2 Mend it: {} (you cannot pay)",
                ow_inventory::money_text(price)
            )
        } else {
            format!("2 Mend it: {}", ow_inventory::money_text(price))
        };
        let state = match in_words(Build::Car, unit.fixings.parts()) {
            Some(words) => format!("{state}. {words}"),
            None => state,
        };
        let mut lines = vec![
            format!("{state}. You have {money}."),
            "1 Get in".to_owned(),
            mend,
        ];
        lines.extend(self.pump_line(index, player.inventory.money_cents));
        lines.push("0 Leave".to_owned());
        lines
    }

    /// Gives a car another colour. It stays the kind of car it was.
    pub(super) fn paint_car(
        &mut self,
        index: usize,
        rgb: [f32; 3],
        context: &mut ServerContext<'_>,
    ) {
        let Some(unit) = self.cars.get_mut(index) else {
            return;
        };
        unit.look.now_rgb = rgb;
        if let Some(Appearance::Figure { color, .. }) =
            context.world.get_mut::<Appearance>(unit.entity)
        {
            *color = super::opaque(rgb);
        }
    }

    /// Paints the nearest car a player stands by with `item`, which is used
    /// up. Returns what to say about it.
    pub(super) fn paint_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        rgb: [f32; 3],
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(index) = self.car_at_hand(peer, context) else {
            return format!("{name}: for a car. Stand by one with your hands free.");
        };
        if self
            .cars
            .get(index)
            .is_some_and(|unit| unit.look.now_rgb == rgb)
        {
            return format!("{name}: the car is that colour already.");
        }
        if !self.uses_up(peer, item) {
            return format!("{name}: you have none.");
        }
        self.paint_car(index, rgb, context);
        self.equipment.watch.cars_painted += 1;
        format!("{name}: sprayed on. The car looks like new.")
    }
}
