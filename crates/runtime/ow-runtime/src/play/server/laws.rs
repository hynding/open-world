//! What the world itself is like, and changing it while the world is played.
//!
//! The rules under `world.*` hold for everything: gravity, the air, the water, grip and
//! bounce. The other models say how something is made, as if it were on Earth, and what it
//! comes to in this world is worked out here once, from both. The rules a session tells of
//! are always those as made; whoever is told them works out the same.
//!
//! Whoever has a world to themselves may ask for other laws of it at any moment, and so may
//! the moderators of a shared one.

use super::PlayServer;
use super::challenges::device_of;
use super::craft::GearRules;
use super::stage::{course_of, mixed};
use crate::{LawAsks, ServerContext};
use ow_character::CharacterRules;
use ow_destruction::DestructionRules;
use ow_nature::NatureRules;
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::Surfaces;
use ow_port_telemetry::Severity;
use ow_rules::{RuleError, RuleSet};
use ow_session::{Wanted, WorldLaws};
use ow_traffic::EmergencyRules;
use ow_vehicles::CarRules;
use ow_weather::WeatherRules;

/// How long after a world has begun its laws may be changed without what is being timed in
/// it counting as another course, in seconds: a client asks for its player's as it joins.
const SETTLES_S: f64 = 10.0;
/// The rules besides those of the world that may be asked for, and between what values.
const ASKED_TOO: [(&str, (f64, f64)); 3] = [
    ("destruction.strength_scale", (0.01, 100.0)),
    ("weather.wind_scale", (0.0, 10.0)),
    ("emergency.death", (0.0, 2.0)),
];

/// The rules of everything that moves by the models of this workspace.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Models {
    pub(crate) character: CharacterRules,
    pub(crate) car: CarRules,
    pub(crate) gear: GearRules,
}

impl Models {
    /// The realistic or the arcade presets.
    pub(crate) fn preset(arcade: bool) -> Self {
        let (character, car) = if arcade {
            (CharacterRules::arcade(), CarRules::arcade())
        } else {
            (CharacterRules::realistic(), CarRules::realistic())
        };
        Self {
            character,
            car,
            gear: GearRules::preset(arcade),
        }
    }

    /// Lays a rule set over them.
    pub(crate) fn apply(&mut self, rules: &RuleSet) -> Result<(), RuleError> {
        self.character.apply(rules)?;
        self.car.apply(rules)?;
        self.gear.apply(rules)
    }

    /// Every value as a rule set.
    pub(crate) fn rule_set(&self) -> RuleSet {
        let mut rules = self.character.rule_set();
        rules.overlay(&self.car.rule_set());
        rules.overlay(&self.gear.rule_set());
        rules
    }

    /// What they come to in the world whose nature is among them.
    #[must_use]
    pub(crate) fn in_world(&self) -> Self {
        Self {
            character: self.character.in_world(&self.gear.nature),
            car: car_in_world(&self.car, &self.gear.nature),
            gear: self.gear.in_world(),
        }
    }
}

/// What a car's rules come to in a world: the air holds it back by how thick it is.
#[must_use]
pub(crate) fn car_in_world(car: &CarRules, nature: &NatureRules) -> CarRules {
    CarRules {
        drag_area_m2: car.drag_area_m2 * nature.air_share(),
        ..*car
    }
}

/// How much slower than usual the traffic goes, as it has to stop on what grip there is.
pub(super) fn traffic_pace(nature: &NatureRules) -> f64 {
    (nature.grip * nature.pull_share()).clamp(0.0, 1.0).sqrt()
}

/// What is kept about the laws of the world.
#[derive(Debug, Clone)]
pub(super) struct Laws {
    /// The models as the rules have them, before the world they are in is reckoned with.
    pub(super) made: Models,
    /// Whether the world was set up by the arcade presets.
    set_up_arcade: bool,
    /// The rules of the session's mods, and those it was set up with besides.
    of_mods: RuleSet,
    set_up: RuleSet,
    /// What has been asked for since.
    asked: Wanted,
}

impl Laws {
    pub(super) fn new(made: Models, arcade: bool, of_mods: RuleSet, set_up: RuleSet) -> Self {
        Self {
            made,
            set_up_arcade: arcade,
            of_mods,
            set_up,
            asked: Wanted::default(),
        }
    }
}

/// The rules someone asks for, if all of them may be.
fn read_asked(text: &str) -> Result<RuleSet, String> {
    let rules = RuleSet::parse(text).map_err(|error| error.to_string())?;
    let mut nature = NatureRules::default();
    let mut of_world = RuleSet::new();
    for (name, value) in rules.iter() {
        if name.starts_with("world.") {
            of_world
                .set(name, value)
                .map_err(|error| error.to_string())?;
            continue;
        }
        let Some((_, (least, most))) = ASKED_TOO.iter().find(|(known, _)| *known == name) else {
            return Err(format!("{name} cannot be changed while playing"));
        };
        if !(*least..=*most).contains(&value) {
            return Err(format!("{name} goes from {least} to {most}"));
        }
    }
    nature.apply(&of_world).map_err(|error| error.to_string())?;
    Ok(rules)
}

impl PlayServer {
    /// What the world itself is like.
    pub(super) fn nature(&self) -> &NatureRules {
        &self.gear.nature
    }

    /// Answers whoever asks for other laws of the world.
    pub(super) fn step_laws(&mut self, context: &mut ServerContext<'_>) {
        if let Some(playback) = &self.playback {
            for wanted in playback.changes_now() {
                let _ = self.change_laws(wanted, context);
            }
            return;
        }
        let asks = context
            .world
            .resource_mut::<LawAsks>()
            .map(|asks| std::mem::take(&mut asks.0))
            .unwrap_or_default();
        for (peer, wanted) in asks {
            if wanted == self.laws.asked {
                continue;
            }
            let theirs = !context.ports.net.capabilities().remote || device_of(peer, context).1;
            let done = if theirs {
                self.change_laws(wanted, context)
            } else {
                Err("Only a moderator can do that.".to_owned())
            };
            if let Err(why) = done {
                send(peer, &WorldLaws::Refused(why), context);
            }
        }
    }

    /// Has the world go by other laws from now on.
    fn change_laws(
        &mut self,
        wanted: Wanted,
        context: &mut ServerContext<'_>,
    ) -> Result<(), String> {
        self.lay_laws(wanted.clone(), context)?;
        self.note_changed(&wanted, context);
        Ok(())
    }

    /// Whether a rule is one of those that are laid over each other and worked out anew
    /// whenever one of them changes.
    pub(super) fn is_of_the_laws(&self, name: &str) -> bool {
        self.laws.made.rule_set().get(name).is_some()
            || ASKED_TOO.iter().any(|(known, _)| *known == name)
    }

    /// Changes one of those rules, whatever has been asked for before.
    pub(super) fn change_law(
        &mut self,
        rule: &RuleSet,
        context: &mut ServerContext<'_>,
    ) -> Result<(), String> {
        let before = self.laws.clone();
        self.keep_rule(rule);
        let mut asked = RuleSet::parse(&before.asked.rules).unwrap_or_default();
        for (name, value) in rule.iter() {
            if asked.get(name).is_some() {
                let _ = asked.set(name, value);
            }
        }
        let wanted = Wanted {
            rules: asked.to_text(),
            ..before.asked.clone()
        };
        let done = self.lay_laws(wanted, context);
        if done.is_err() {
            self.laws = before;
        }
        done
    }

    /// Keeps a rule that was changed while the world ran, for when its laws are laid anew.
    pub(super) fn keep_rule(&mut self, rule: &RuleSet) {
        self.laws.set_up.overlay(rule);
        self.config.rules.overlay(rule);
    }

    /// Tells everybody the rules that are in force.
    pub(super) fn tell_rules_in_force(&self, context: &mut ServerContext<'_>) {
        let text = self.rules_in_force().to_text();
        if let Some(greeting) = context.world.resource_mut::<crate::Greeting>() {
            greeting.rules.clone_from(&text);
        }
        let told = WorldLaws::InForce(text);
        // A recording that is played back has nobody to tell.
        let heard_by = self.players.keys().filter(|_| self.playback.is_none());
        for peer in heard_by.copied().collect::<Vec<_>>() {
            send(peer, &told, context);
        }
    }

    /// Has the world go by what it was set up with and what is asked for over that.
    fn lay_laws(&mut self, wanted: Wanted, context: &mut ServerContext<'_>) -> Result<(), String> {
        let asked = read_asked(&wanted.rules)?;
        let arcade = wanted.arcade.unwrap_or(self.laws.set_up_arcade);
        let mut own = self.laws.set_up.clone();
        own.overlay(&asked);
        let mut rules = self.laws.of_mods.clone();
        rules.overlay(&own);
        // A scenario is played by its own rules, whatever is asked for.
        rules.overlay(&self.config.scenario.rules);

        let mut made = Models::preset(arcade);
        let mut destruction = DestructionRules::default();
        let mut weather = WeatherRules::default();
        let mut emergency = EmergencyRules::default();
        made.apply(&rules)
            .and_then(|()| destruction.apply(&rules))
            .and_then(|()| weather.apply(&rules))
            .and_then(|()| emergency.apply(&rules))
            .map_err(|error| error.to_string())?;

        self.laws.made = made;
        self.laws.asked = wanted;
        let here = made.in_world();
        self.character_rules = here.character;
        self.car_rules = here.car;
        self.gear = here.gear;
        for unit in &mut self.cars {
            unit.made = unit.kind.rules(&self.car_rules);
            unit.car.rules = self.garage.tune.tuned(&unit.made, unit.stages);
        }
        self.damage.rules.strength_scale = destruction.strength_scale;
        self.medics.rules.death = emergency.death;
        self.weather_model.set_wind_scale(weather.wind_scale);
        let surfaces = self.gear.nature;
        context.ports.physics.set_surfaces(Surfaces {
            grip: surfaces.grip as f32,
            bounce: surfaces.bounce as f32,
        });
        self.wake_everything(context);

        // What is timed from here on is timed in another world.
        self.config.rules = own;
        self.config.arcade = arcade;
        self.course = course_of(&self.config);
        if context.clock.simulated_seconds() > SETTLES_S {
            self.course = mixed(self.course);
            for player in self.players.values_mut() {
                if let Some(chosen) = &mut player.chosen {
                    chosen.course = mixed(chosen.course);
                }
            }
        }

        self.tell_rules_in_force(context);
        let nature = self.gear.nature;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the laws of the world are changed: gravity {} m/s2, air {} kg/m3, grip {}, \
                 bounce {}, {}",
                nature.gravity_m_s2,
                nature.air_density_kg_m3,
                nature.grip,
                nature.bounce,
                if arcade { "arcade" } else { "realistic" },
            ),
        );
        Ok(())
    }

    /// Wakes every loose thing, so that what lies still feels what has changed.
    fn wake_everything(&self, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        let bodies = self
            .props
            .iter()
            .map(|prop| prop.body)
            .chain(
                self.cars
                    .iter()
                    .filter(|unit| !unit.gone)
                    .map(|unit| unit.body),
            )
            .chain(self.damage.loose());
        for body in bodies.collect::<Vec<_>>() {
            if let Ok(state) = physics.body_state(body) {
                let _ =
                    physics.set_body_velocity(body, state.linear_velocity, state.angular_velocity);
            }
        }
    }

    /// Notes in the recording being made that the laws were changed.
    fn note_changed(&self, wanted: &Wanted, context: &mut ServerContext<'_>) {
        if self.config.record
            && let Some(recording) = context
                .world
                .resource_mut::<crate::play::replay::Recording>()
        {
            let tick = recording.ticks.len() as u64;
            recording.changes.push((tick, wanted.clone()));
        }
    }
}

fn send(peer: PeerId, laws: &WorldLaws, context: &mut ServerContext<'_>) {
    let ports = &mut *context.ports;
    if let Err(error) = ports
        .net
        .send(peer, Delivery::ReliableOrdered, laws.encode())
    {
        ports.telemetry.log(
            Severity::Warning,
            "play",
            &format!("the world's laws not sent to peer {}: {error}", peer.0),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_laws_of_the_world_can_be_asked_for() {
        assert!(read_asked("world.gravity_m_s2 1.62\nweather.wind_scale 3").is_ok());
        assert!(read_asked("").is_ok());
        for bad in [
            "economy.starting_money 1000000",
            "world.gravity_m_s2 -5",
            "world.gravty 5",
            "weather.wind_scale 1000",
            "destruction.strength_scale 0",
        ] {
            assert!(read_asked(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn on_earth_everything_is_as_it_was_made() {
        for arcade in [false, true] {
            let made = Models::preset(arcade);
            assert_eq!(made.in_world(), made);
        }
    }

    #[test]
    fn what_is_told_brings_whoever_hears_it_to_the_same_world() {
        let mut made = Models::preset(true);
        let moon = "world.gravity_m_s2 1.62\nworld.air_density_kg_m3 0.5";
        made.apply(&RuleSet::parse(moon).unwrap()).unwrap();
        let mut told = Models::preset(false);
        told.apply(&RuleSet::parse(&made.rule_set().to_text()).unwrap())
            .unwrap();
        assert_eq!(told.in_world(), made.in_world());
        assert_ne!(told.in_world(), made);
        assert!(made.in_world().character.jump_height_m > made.character.jump_height_m * 5.0);
    }
}
