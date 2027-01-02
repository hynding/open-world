//! What a line of the console does to a thing or to the world.
//!
//! Nothing here asks who gave it: that is settled before. It goes by where things are in the
//! world and by nothing of a client's view, so that a recording comes out the same.

use super::tell::middle_of;
use super::tile_id;
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::damage::Damage;
use ow_character::heading_vector;
use ow_destruction::{Condition, ObjectKey, ObjectKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::{Action, Command, Field, Happening, Subject, TileAt};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_sky::WorldTime;
use ow_weather::WeatherKind;

/// How far off a bridge may be that is to come down, in metres.
const BRIDGE_WITHIN_M: f64 = 400.0;
/// How whole a thing is left that is wrecked, as a share: a knock more and it is done for.
const WRECKED_LEAVES: f64 = 0.05;
/// How far before a player something is put, in metres, and how much farther for every metre
/// it is long.
const BEFORE_M: f64 = 2.5;
/// How far from the middle of a thing somebody is put who goes to it, in metres.
const BESIDE_M: f64 = 3.0;
/// How fast something goes that is pushed, along the ground and upward, in metres per second.
const PUSHED_M_S: (f64, f64) = (6.0, 1.5);
/// How far over the ground something loose is put down, in metres.
const PUT_DOWN_M: f64 = 0.6;

/// What is said of a change that a kind of thing does not take.
fn cannot(action: &str) -> String {
    format!("\"{action}\" does nothing for that")
}

fn done(is_done: bool, says: &str, otherwise: &str) -> Result<String, String> {
    if is_done {
        Ok(says.to_owned())
    } else {
        Err(otherwise.to_owned())
    }
}

impl PlayServer {
    /// Does what a command says that changes the world, for a player and about a thing.
    /// Returns what they are told.
    pub(super) fn change(
        &mut self,
        peer: PeerId,
        subject: Option<Subject>,
        command: &Command,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let is_about_it = matches!(
            command,
            Command::Do(action) if *action != Action::Go
        ) || matches!(command, Command::Set(..));
        let subject = match subject {
            Some(subject) if is_about_it => Some(self.woken(peer, subject, context)),
            subject => subject,
        };
        let about = || subject.ok_or_else(|| "Look at something first, or pick it".to_owned());
        match command {
            Command::Do(action) => self.do_to(peer, about()?, *action, context),
            Command::Set(field, value) => self.set_of(about()?, *field, *value, context),
            Command::Rule(name, Some(value)) => self.set_rule(name, *value, context),
            Command::Travel(latitude, longitude) => done(
                self.send_player(peer, *latitude, *longitude),
                "You will be there in a moment",
                "Get out of what you are in first",
            ),
            Command::Hour(hour) => {
                let now = self.hour(context.clock.simulated_seconds());
                let ahead = (hour - now).rem_euclid(24.0);
                let start = self.config.start_time.unix_seconds;
                self.config.start_time = WorldTime::from_unix_seconds(start + ahead * 3_600.0);
                Ok(format!("The clock went on by {ahead:.1} hours"))
            }
            Command::Weather(None) => {
                self.weather_model.hold(None);
                Ok("The weather changes by itself again".to_owned())
            }
            Command::Weather(Some(words)) => {
                let kind = WeatherKind::from_words(words).ok_or_else(|| {
                    let all: Vec<&str> = WeatherKind::ALL.iter().map(|it| it.words()).collect();
                    format!("The kinds of weather are {}", all.join(", "))
                })?;
                self.weather_model.hold(Some(kind));
                Ok(format!("From now on: {}", kind.words()))
            }
            Command::Money(cents) => {
                let player = self.players.get_mut(&peer);
                let inventory = &mut player.ok_or("You are not here")?.inventory;
                inventory.money_cents = inventory.money_cents.saturating_add(*cents).max(0);
                let money = ow_inventory::money_text(inventory.money_cents);
                Ok(format!("You have {money}"))
            }
            Command::Give(words, count) => self.give(peer, words, *count),
            Command::Happen(what) => self.happen(peer, *what, context),
            _ => Err("That changes nothing".to_owned()),
        }
    }

    /// Turns a parked car into one that can be changed, and has whoever looks at it look at
    /// that one. Anything else stays what it is.
    fn woken(
        &mut self,
        peer: PeerId,
        subject: Subject,
        context: &mut ServerContext<'_>,
    ) -> Subject {
        let Subject::Loose(id) = subject else {
            return subject;
        };
        let entity = Self::shown(id, context);
        let parked = self.kerb.parked().find(|it| Some(it.entity()) == entity);
        let Some(key) = parked.map(|it| it.key) else {
            return subject;
        };
        let index = self.wake(key, context);
        let Some(unit) = index.and_then(|index| self.cars.get(index)) else {
            return subject;
        };
        let now = Subject::Car(unit.net_id.0);
        if let Some(view) = self.inspect.views.get_mut(&peer) {
            view.becomes(subject, now);
        }
        now
    }

    fn give(&mut self, peer: PeerId, words: &str, count: u32) -> Result<String, String> {
        let catalogue = &self.town.catalogue;
        let named = |it: &&ow_inventory::Item| it.name.to_lowercase() == words;
        let item = catalogue
            .get(words)
            .or_else(|| catalogue.get(&words.replace('-', "_")))
            .or_else(|| catalogue.items().find(named))
            .ok_or_else(|| format!("There is no \"{words}\". Type items for what there is"))?;
        let (id, name) = (item.id.clone(), item.name.clone());
        let player = self.players.get_mut(&peer).ok_or("You are not here")?;
        player
            .inventory
            .add(&id, count, catalogue)
            .map_err(|error| error.to_string())?;
        Ok(format!("You have {count} more: {name}"))
    }

    fn happen(
        &mut self,
        peer: PeerId,
        what: Happening,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let here = self.players.get(&peer).map(|player| player.place);
        let busy = "That goes on already, or the rules of this world leave it out";
        match what {
            Happening::Quake(magnitude) => {
                let begins = self.start_quake(magnitude, context);
                done(begins, "The ground shakes", busy)
            }
            Happening::Surge(metres) => done(self.surges.ask(metres), "The sea rises", busy),
            Happening::Tsunami(metres) => done(
                self.surges.ask_tsunami(metres, 0.0),
                "A tsunami is on its way: the sea draws back first",
                busy,
            ),
            Happening::Blackout(seconds) => {
                done(self.power.ask(seconds), "The power goes out", busy)
            }
            Happening::Landslide => done(
                self.slides.ask(),
                "A bank comes down, if there is a steep one near by",
                busy,
            ),
            Happening::Bridge => done(
                here.is_some_and(|at| self.bridges.ask(at, BRIDGE_WITHIN_M)),
                "A bridge gives way, if there is one near by",
                busy,
            ),
            Happening::Sewer => done(
                self.underground.sewers.ask(),
                "A sewer runs over, if there is one near by",
                busy,
            ),
            Happening::Main => done(
                self.water_mains.ask(0.0),
                "A water main bursts, if there is a street near by",
                busy,
            ),
            Happening::Gas => done(
                self.gas.ask(0.0),
                "A gas main leaks, if there is a street near by",
                busy,
            ),
            Happening::Fire(within_m) => {
                let here = here.ok_or("You are not here")?;
                match self.light_nearest_tree(here, within_m) {
                    Some(away_m) => Ok(format!("A tree burns {away_m:.0} m from you")),
                    None => Err("No tree near by can burn".to_owned()),
                }
            }
        }
    }

    /// The place on the ground so far before a player.
    fn before(&self, peer: PeerId, by_m: f64) -> Option<(Geodetic, f64)> {
        let player = self.players.get(&peer)?;
        let facing_rad = player.character.facing_rad;
        let frame = LocalFrame::at(player.place);
        let mut at = Geodetic::from_ecef(frame.to_world(heading_vector(facing_rad) * by_m));
        let near_m = player.place.height_m + 1.0;
        at.height_m = self
            .ground
            .floor_m(at.latitude_rad, at.longitude_rad, near_m)
            .unwrap_or(player.place.height_m);
        Some((at, facing_rad))
    }

    fn do_to(
        &mut self,
        peer: PeerId,
        subject: Subject,
        action: Action,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        match action {
            Action::Go => return self.go_to(peer, subject, context),
            Action::Bring => return self.bring_here(peer, subject, context),
            _ => {}
        }
        let here = self.players.get(&peer).map(|player| player.place);
        let here = here.ok_or("You are not here")?;
        let gone = "It is not there any more";
        match subject {
            Subject::Person(id) => match action {
                Action::Stop => done(
                    self.hold_person(id, true),
                    "They stay until you type on",
                    "They are not on their feet",
                ),
                Action::On => done(
                    self.hold_person(id, false),
                    "They go on with their day",
                    "They are not on their feet",
                ),
                Action::Frighten => done(
                    self.frighten_person(id, here),
                    "They run",
                    "Nothing frightens them just now",
                ),
                Action::Knock | Action::Push => done(
                    self.knock_person(id, context.world),
                    "They fall",
                    "They are down already",
                ),
                Action::Heal | Action::Mend => {
                    done(self.heal_person(id), "They are well again", gone)
                }
                Action::Remove => done(
                    self.remove_person(id, context.world, context.ports.physics.as_mut()),
                    "They are gone",
                    gone,
                ),
                _ => Err(cannot(action.word())),
            },
            Subject::Player(id) => match action {
                Action::Heal | Action::Mend => {
                    let most = self.character_rules.health;
                    let player = self.players.get_mut(&PeerId(id)).ok_or(gone)?;
                    if !player.character.is_alive() {
                        return Err("They are past that; they come back by themselves".to_owned());
                    }
                    player.character.health = most;
                    player.hurt = None;
                    Ok("As well as can be".to_owned())
                }
                _ => Err(cannot(action.word())),
            },
            Subject::Car(id) => self.do_to_car(id, here, action, context),
            Subject::Traffic(id) => match action {
                Action::Stop => done(
                    self.halt_traffic(id, true),
                    "It stands until you type on",
                    gone,
                ),
                Action::On => done(self.halt_traffic(id, false), "It drives on", gone),
                Action::BreakDown => {
                    self.break_traffic_down(id)?;
                    Ok("Its engine gives up".to_owned())
                }
                Action::Flat => done(self.flatten_traffic(id), "It has a flat tyre", gone),
                Action::Mend => {
                    self.mend_traffic(id)?;
                    Ok("It is as good as new".to_owned())
                }
                Action::Fill => done(self.set_traffic(id, Field::Fuel, 1.0), "It is full", gone),
                Action::Wreck => done(
                    self.set_traffic(id, Field::Health, WRECKED_LEAVES),
                    "A knock more and it is done for",
                    gone,
                ),
                Action::Remove => done(self.remove_traffic(id, context), "It is gone", gone),
                _ => Err(cannot(action.word())),
            },
            Subject::Craft(id) => self.do_to_craft(id, action, context),
            Subject::Animal(id) => {
                let entity = Self::shown(id, context).ok_or(gone)?;
                match action {
                    Action::Frighten => done(
                        self.wildlife.frighten_beast(entity, here.to_ecef()),
                        "It flees",
                        gone,
                    ),
                    Action::Knock | Action::Push => done(
                        self.knock_beast(entity, here.to_ecef()),
                        "It falls",
                        "It is down already, or it swims",
                    ),
                    Action::Remove => done(self.remove_beast(entity, context), "It is gone", gone),
                    _ => Err(cannot(action.word())),
                }
            }
            Subject::Pet(id) => match action {
                Action::Remove => done(
                    self.pets.remove_stray(id, context.world),
                    "It is gone",
                    "It belongs to somebody",
                ),
                _ => Err(cannot(action.word())),
            },
            Subject::Loose(id) => self.do_to_loose(id, here, action, context),
            Subject::Building(tile, index) => self.do_to_building((tile, index), action, context),
            Subject::Tree(tile, index) => {
                let key = Damage::tree_key(index);
                self.do_to_standing((tile, key), here, action, context)
            }
            Subject::Fixed(tile, number) => {
                let key = ObjectKey::new(ObjectKind::Prop, number);
                self.do_to_standing((tile, key), here, action, context)
            }
            Subject::Ground(..) => Err(cannot(action.word())),
        }
    }

    fn do_to_car(
        &mut self,
        id: u64,
        here: Geodetic,
        action: Action,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let (index, _) = self.car_at(id).ok_or("It is not there any more")?;
        let Some(unit) = self.cars.get_mut(index) else {
            return Err("It is not there any more".to_owned());
        };
        match action {
            Action::Mend => {
                unit.health = 1.0;
                unit.mending = false;
                unit.fixings.mend();
                self.equipment.holes.mend(unit.body);
                unit.car.parts = unit.fixings.parts();
                self.set_tyres_flat(index, false);
                Ok("It is as good as new".to_owned())
            }
            Action::Fill => {
                unit.fuel = 1.0;
                Ok("It is full".to_owned())
            }
            Action::Wreck => {
                unit.health = WRECKED_LEAVES;
                Ok("A knock more and it is done for".to_owned())
            }
            Action::Flat => {
                self.set_tyres_flat(index, true);
                Ok("Its tyres are flat".to_owned())
            }
            Action::Stop => {
                let physics = &mut context.ports.physics;
                let _ = physics.set_body_velocity(unit.body, Vec3::ZERO, Vec3::ZERO);
                self.car_put_down_going(index, Vec3::ZERO);
                Ok("It stands".to_owned())
            }
            Action::Push => {
                let velocity = pushed(unit.place.to_ecef(), here);
                let physics = &mut context.ports.physics;
                let _ = physics.set_body_velocity(unit.body, velocity, Vec3::ZERO);
                self.car_put_down_going(index, velocity);
                Ok("It goes".to_owned())
            }
            Action::Remove if unit.driver.is_some() => Err("Somebody drives it".to_owned()),
            Action::Remove => {
                self.send_off_car(index, context);
                Ok("It is gone".to_owned())
            }
            _ => Err(cannot(action.word())),
        }
    }

    fn do_to_craft(
        &mut self,
        id: u64,
        action: Action,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let at = self.crafts.iter().position(|unit| unit.net_id.0 == id);
        let (Some(index), Some(unit)) = (at, at.and_then(|at| self.crafts.get_mut(at))) else {
            return Err("It is not there any more".to_owned());
        };
        match action {
            Action::Mend => {
                unit.mend();
                unit.repaint(context.world);
                if let Some(body) = unit.solid {
                    self.equipment.holes.mend(body);
                }
                let fixings = unit.wear.fixings.as_ref();
                if let Some(parts) = fixings.map(|it| it.parts()) {
                    crate::play::server::parts::show_parts(context.world, unit.entity, parts);
                }
                Ok("It is as good as new".to_owned())
            }
            Action::Fill => {
                let has_tank = unit.tank_l(&self.garage.fuel).is_some();
                if has_tank {
                    unit.fuel = 1.0;
                }
                done(has_tank, "It is full", "It has no tank")
            }
            Action::Wreck => {
                unit.wear.health = WRECKED_LEAVES;
                Ok("A knock more and it is done for".to_owned())
            }
            Action::Remove if unit.rider.is_some() => Err("Somebody has it".to_owned()),
            Action::Remove => {
                self.send_off_craft(index, context);
                Ok("It is gone".to_owned())
            }
            _ => Err(cannot(action.word())),
        }
    }

    fn do_to_loose(
        &mut self,
        id: u64,
        here: Geodetic,
        action: Action,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let entity = Self::shown(id, context).ok_or("It is not there any more")?;
        let prop = self.props.iter().find(|prop| prop.entity == entity);
        let body = prop.map(|prop| prop.body);
        let body = body.ok_or("That belongs to something that goes on here, and is left alone")?;
        let physics = &mut context.ports.physics;
        match action {
            Action::Push | Action::Knock => {
                let state = physics
                    .body_state(body)
                    .map_err(|error| error.to_string())?;
                let velocity = pushed(state.transform.translation, here);
                let _ = physics.set_body_velocity(body, velocity, Vec3::ZERO);
                Ok("It goes".to_owned())
            }
            Action::Stop => {
                let _ = physics.set_body_velocity(body, Vec3::ZERO, Vec3::ZERO);
                Ok("It stands".to_owned())
            }
            Action::Remove => {
                let _ = physics.remove_body(body);
                context.world.despawn(entity);
                self.props.retain(|prop| prop.body != body);
                Ok("It is gone".to_owned())
            }
            _ => Err(cannot(action.word())),
        }
    }

    fn do_to_building(
        &mut self,
        (tile, index): (TileAt, u32),
        action: Action,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let key = (tile_id(tile), index);
        let building = self.building_at(tile, index).cloned();
        let building = building.ok_or("It is not there any more")?;
        match action {
            Action::Collapse => Ok(self.fall(key, &building, context)),
            Action::Mend => {
                let object = ObjectKey::new(ObjectKind::Building, index);
                let whole = super::super::mending::mended(self.condition_of(tile, object));
                self.damage.rebuild(key.0, index);
                self.damage.book.set(key.0, object, whole);
                self.damage.sweep((key.0, object), context);
                self.let_through_broken_windows();
                Ok("It is as it was built".to_owned())
            }
            Action::Remove => {
                Err("The place editor takes buildings away; here they can only fall".to_owned())
            }
            _ => Err(cannot(action.word())),
        }
    }

    fn do_to_standing(
        &mut self,
        (tile, key): (TileAt, ObjectKey),
        here: Geodetic,
        action: Action,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let id = tile_id(tile);
        let mut condition = self.condition_of(tile, key);
        let is_tree = key.kind == ObjectKind::Tree;
        match action {
            Action::Fell | Action::Knock | Action::Push => done(
                self.damage.bring_down((id, key), here.to_ecef(), context),
                "Down it comes",
                "It is down already",
            ),
            Action::Remove => {
                self.damage.bring_down((id, key), here.to_ecef(), context);
                self.damage.sweep((id, key), context);
                Ok("It is gone".to_owned())
            }
            Action::Mend => {
                self.damage.book.set(id, key, Condition::AS_BUILT);
                self.damage.sweep((id, key), context);
                Ok("It is as it was".to_owned())
            }
            Action::Burn if is_tree => {
                if !Damage::burns(&self.damage.fire_rules) {
                    return Err("The rules of this world let nothing burn".to_owned());
                }
                if condition.is_destroyed() {
                    return Err("It is down already".to_owned());
                }
                condition.burning = true;
                self.damage.book.set(id, key, condition);
                Ok("It burns".to_owned())
            }
            Action::Douse if is_tree => {
                let burnt = std::mem::take(&mut condition.burning);
                self.damage.book.set(id, key, condition);
                done(burnt, "The fire is out", "It does not burn")
            }
            Action::Wreck => {
                self.leave_at((tile, key), WRECKED_LEAVES);
                Ok("A knock more and it is done for".to_owned())
            }
            _ => Err(cannot(action.word())),
        }
    }

    /// Sets how whole something of a tile is, which stays up.
    fn leave_at(&mut self, (tile, key): (TileAt, ObjectKey), share: f64) -> bool {
        let mut condition = self.condition_of(tile, key);
        if condition.is_destroyed() {
            return false;
        }
        condition.integrity = share as f32;
        self.damage.book.set(tile_id(tile), key, condition);
        true
    }

    fn set_of(
        &mut self,
        subject: Subject,
        field: Field,
        value: f64,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let word = field.word();
        let refused = || Err(format!("It has no \"{word}\" to set"));
        let is_set = match (subject, field) {
            (Subject::Person(id), Field::Walk) => self.set_person_pace(id, value),
            (Subject::Player(id), Field::Health) => {
                let most = self.character_rules.health;
                let player = self.players.get_mut(&PeerId(id));
                let player = player.filter(|player| player.character.is_alive());
                player.is_some_and(|player| {
                    // Nobody dies of a word.
                    player.character.health = (most * value).max(1.0);
                    true
                })
            }
            (Subject::Car(id), Field::Fuel | Field::Health | Field::Speed) => {
                let found = self.car_at(id).map(|(index, _)| index);
                let index = found.ok_or("It is not there any more")?;
                let Some(unit) = self.cars.get_mut(index) else {
                    return refused();
                };
                match field {
                    Field::Fuel => unit.fuel = value,
                    Field::Health => unit.health = value,
                    _ => {
                        let frame = LocalFrame::at(unit.place);
                        let ahead = heading_vector(unit.heading_rad) * value;
                        let velocity = frame.direction_to_world(ahead).as_vec3();
                        let physics = &mut context.ports.physics;
                        let _ = physics.set_body_velocity(unit.body, velocity, Vec3::ZERO);
                        self.car_put_down_going(index, velocity);
                    }
                }
                true
            }
            (Subject::Craft(id), Field::Fuel | Field::Health) => {
                let fuel_rules = &self.garage.fuel;
                let mut crafts = self.crafts.iter_mut();
                let Some(unit) = crafts.find(|unit| unit.net_id.0 == id) else {
                    return refused();
                };
                match field {
                    Field::Fuel if unit.tank_l(fuel_rules).is_none() => return refused(),
                    Field::Fuel => unit.fuel = value,
                    _ => unit.wear.health = value,
                }
                true
            }
            (Subject::Traffic(id), _) => self.set_traffic(id, field, value),
            (Subject::Pet(id), Field::Tame) => self.pets.set_trust(id, value),
            (Subject::Tree(tile, index), Field::Health) if value > 0.0 => {
                self.leave_at((tile, Damage::tree_key(index)), value)
            }
            (Subject::Fixed(tile, number), Field::Health) if value > 0.0 => {
                self.leave_at((tile, ObjectKey::new(ObjectKind::Prop, number)), value)
            }
            (Subject::Building(tile, index), Field::Health) if value > 0.0 => {
                let key = ObjectKey::new(ObjectKind::Building, index);
                self.leave_at((tile, key), value)
            }
            _ => return refused(),
        };
        if is_set {
            Ok(format!("Its {word} is {value:.2}"))
        } else {
            refused()
        }
    }

    fn go_to(
        &mut self,
        peer: PeerId,
        subject: Subject,
        context: &ServerContext<'_>,
    ) -> Result<String, String> {
        let at = self.place_of_subject(subject, context);
        let at = at.ok_or("It is not there any more")?;
        let here = self.players.get(&peer).map(|player| player.place);
        let here = here.ok_or("You are not here")?;
        let beside_m = match subject {
            Subject::Ground(..) => 0.0,
            Subject::Building(tile, index) => {
                let building = self.building_at(tile, index);
                building.and_then(middle_of).map_or(0.0, |(_, far_m)| far_m) + BESIDE_M
            }
            Subject::Craft(_) => BESIDE_M * 2.0,
            _ => BESIDE_M,
        };
        // On the side they come from.
        let frame = LocalFrame::at(at);
        let way = frame.to_local(here.to_ecef());
        let way = DVec3::new(way.x, 0.0, way.z).normalize_or(DVec3::X);
        let to = Geodetic::from_ecef(frame.to_world(way * beside_m));
        done(
            self.send_player(peer, to.latitude_deg(), to.longitude_deg()),
            "You are there",
            "Get out of what you are in first",
        )
    }

    fn bring_here(
        &mut self,
        peer: PeerId,
        subject: Subject,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let long_m = match subject {
            Subject::Car(id) => self
                .car_at(id)
                .map_or(0.0, |(_, unit)| unit.made.length_m * 0.5),
            _ => 0.0,
        };
        let before = self.before(peer, BEFORE_M + long_m);
        let (at, facing_rad) = before.ok_or("You are not here")?;
        let is_brought = match subject {
            Subject::Person(id) => self.move_person(id, at, context.world),
            Subject::Player(id) if PeerId(id) != peer => {
                self.send_player(PeerId(id), at.latitude_deg(), at.longitude_deg())
            }
            Subject::Car(id) => match self.car_at(id).map(|(index, unit)| (index, unit.driver)) {
                Some((index, None)) => {
                    let across_rad = facing_rad + std::f64::consts::FRAC_PI_2;
                    self.stand_car_at(index, at, across_rad, context);
                    true
                }
                _ => false,
            },
            Subject::Loose(id) => {
                let entity = Self::shown(id, context);
                let prop = self.props.iter().find(|prop| Some(prop.entity) == entity);
                let Some(body) = prop.map(|prop| prop.body) else {
                    return Err(cannot("bring"));
                };
                let mut over = at;
                over.height_m += PUT_DOWN_M;
                let frame = LocalFrame::at(over);
                let transform = Transform::from_translation(frame.origin)
                    .with_rotation(frame.orientation().as_quat());
                let physics = &mut context.ports.physics;
                let _ = physics.set_body_velocity(body, Vec3::ZERO, Vec3::ZERO);
                physics.set_body_transform(body, transform).is_ok()
            }
            _ => return Err(cannot("bring")),
        };
        done(
            is_brought,
            "Here it is",
            "Somebody has it, or it lies where it is",
        )
    }
}

/// How something at a place goes that is pushed away from another, in metres per second.
fn pushed(at: DVec3, from: Geodetic) -> Vec3 {
    let up = LocalFrame::at(from).up;
    let way = at - from.to_ecef();
    let level = (way - up * way.dot(up)).normalize_or(DVec3::X);
    (level * PUSHED_M_S.0 + up * PUSHED_M_S.1).as_vec3()
}
