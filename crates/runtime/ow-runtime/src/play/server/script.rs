//! The scenario's script.
//!
//! A scenario may carry a script. The server loads it into the scripting
//! adapter and calls the functions it defines: `start()` once the first
//! player stands in the world, `tick(seconds)` once a second,
//! `step_done(number)` as each step completes and `finished()` after the
//! last, and `again()` whenever an attempt has failed or a timed scenario
//! is to be tried again. A `script` step is done when the function it names returns
//! true. The script reaches the world only through the functions listed
//! in [`HOST_FUNCTIONS`]; whatever it does is decided by the clock and
//! the players' controls alone, so a replay runs it the same way again.

use super::mods::{OF_SCENARIOS, permission_for};
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_built::Supply;
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_script::{ScriptHandle, ScriptHost, ScriptValue};
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_sky::WorldTime;
use ow_weather::WeatherKind;

/// The most operations one call into the script may use.
const OPERATION_BUDGET: u64 = 200_000;
/// How often a `script` step's function is asked, in ticks.
const ASK_EVERY_TICKS: u64 = 6;
/// How long something the script said stays in front of the player, in
/// seconds.
pub(super) const SAID_FOR_S: f64 = 8.0;
/// The longest line a script may say or log, in characters.
const LONGEST_LINE: usize = 200;
/// The most values a script may keep for one player.
const MOST_KEPT: usize = 64;

/// The functions a scenario's script may call, with what each takes and
/// gives.
pub const HOST_FUNCTIONS: [(&str, &str); 48] = [
    ("log(text)", "writes a line to the server's log"),
    ("say(text)", "shows the player a line for a few seconds"),
    ("seconds()", "seconds of play since the session started"),
    ("hour()", "the hour of the local day, 0 to 24"),
    (
        "set_hour(hour)",
        "moves the clock forward to that hour of the local day",
    ),
    (
        "weather()",
        "the kind of weather in words, such as \"rain\"",
    ),
    (
        "set_weather(words)",
        "holds a kind of weather; \"\" lets it change again",
    ),
    ("rain()", "the rain rate, in millimetres per hour"),
    ("wind()", "the wind speed, in metres per second"),
    ("temperature()", "the air temperature, in degrees Celsius"),
    (
        "activity()",
        "what the player is doing in words, such as \"on foot\"",
    ),
    ("speed()", "the player's speed, in metres per second"),
    (
        "height()",
        "the player's height above the ground, in metres",
    ),
    ("health()", "the player's health, 0 to 1"),
    ("latitude()", "the player's latitude, in degrees"),
    ("longitude()", "the player's longitude, in degrees"),
    (
        "distance_to(latitude, longitude)",
        "metres over the ground to a place given in degrees",
    ),
    ("money()", "the player's money, in cents"),
    (
        "give_money(cents)",
        "gives the player money; a negative amount takes it",
    ),
    ("count(item)", "how many of an item the player carries"),
    ("has(item)", "whether the player carries an item"),
    (
        "give(item)",
        "gives the player one of an item; false if it cannot be carried",
    ),
    (
        "people()",
        "how many people are out on the streets around the players",
    ),
    ("cars()", "how many cars are in traffic around the players"),
    (
        "light_fire(metres)",
        "sets fire to the nearest standing tree within that many metres of the player; false if there is none",
    ),
    ("fires()", "how many things are on fire"),
    (
        "quake(magnitude)",
        "starts an earthquake under the player; false if one is going on or they are switched off",
    ),
    (
        "break_bridge(metres)",
        "has the nearest part of a bridge within so many metres give way, if one can fall",
    ),
    (
        "landslide()",
        "brings a steep bank by a road near the players down; false if the rules have none",
    ),
    (
        "shaking()",
        "how fast the ground is moving, in metres per second",
    ),
    (
        "surge(metres)",
        "starts a storm surge that rises that far; false if one is under way or they are switched off",
    ),
    (
        "waterspout(metres)",
        "starts a waterspout over the sea that far from a player; false if there are as many as there may be or they are switched off",
    ),
    ("waterspouts()", "how many waterspouts there are"),
    (
        "flood()",
        "how far the sea stands over its level, in metres",
    ),
    (
        "tsunami(metres)",
        "warns of a tsunami that comes up that far; false if the sea is off its level already or the rules have none",
    ),
    (
        "cut_power(seconds)",
        "cuts the power for that long; false if it is off already or cuts are switched off",
    ),
    (
        "fail_quarter(what)",
        "has the \"power\", \"water\" or \"phone\" fail in the quarter the player is in, until it is mended; false if it is gone already or the rules have none",
    ),
    (
        "burst_main()",
        "bursts a water main under the road near the player; false if the rules have none",
    ),
    (
        "leak_gas()",
        "has a gas main leak under the road near by; false if none may",
    ),
    (
        "light_gas()",
        "has gas that leaks catch fire; false if none does",
    ),
    (
        "burn_car()",
        "has a car near the players catch fire; false if the rules have none",
    ),
    ("power()", "whether the power is on where the player is"),
    (
        "quarter_has(what)",
        "whether the quarter the player is in has \"power\", \"water\" or \"phone\"",
    ),
    (
        "keep(name, value)",
        "keeps a truth, a number or text for the player under a name until the scenario begins again; a script remembers nothing else between calls",
    ),
    (
        "kept(name)",
        "what was kept for the player under a name, or nothing",
    ),
    (
        "step()",
        "the number of the step the player is on, counted from 1; 0 when all are done",
    ),
    (
        "clock()",
        "how long the player's attempt at a timed scenario has taken, in seconds",
    ),
    (
        "fail(text)",
        "ends the player's attempt for the reason given: the scenario begins again at its first step",
    ),
];

/// The scenario's script, once loaded.
#[derive(Debug, Default)]
pub(super) struct ScenarioScript {
    handle: Option<ScriptHandle>,
    /// Whether loading has been tried.
    tried: bool,
    /// Whether `start()` has been called.
    started: bool,
    /// The last whole second `tick` was called for.
    second: u64,
    /// Whether a failure has been written to the log; only the first is.
    failed: bool,
    ticks: u64,
}

/// Whose script calls.
pub(super) enum Caller {
    /// The scenario's.
    Scenario,
    /// A mod's.
    Mod {
        /// Its place among the mods.
        index: usize,
        /// The number the player it is called for is remembered by.
        who: u64,
        /// What that player is called.
        name: String,
    },
}

/// What a script call may reach.
pub(super) struct Host<'a> {
    pub(super) server: &'a mut PlayServer,
    pub(super) peer: Option<PeerId>,
    pub(super) seconds: f64,
    pub(super) telemetry: &'a mut dyn TelemetryPort,
    pub(super) caller: Caller,
    /// How many functions a mod may still call before this call is over.
    pub(super) asks_left: u32,
}

fn number(arguments: &[ScriptValue], index: usize) -> Result<f64, String> {
    match arguments.get(index) {
        Some(ScriptValue::Float(value)) if value.is_finite() => Ok(*value),
        Some(ScriptValue::Int(value)) => Ok(*value as f64),
        other => Err(format!(
            "argument {} should be a number, not {other:?}",
            index + 1
        )),
    }
}

fn text(arguments: &[ScriptValue], index: usize) -> Result<String, String> {
    match arguments.get(index) {
        Some(ScriptValue::Text(value)) => Ok(value.chars().take(LONGEST_LINE).collect()),
        other => Err(format!(
            "argument {} should be text, not {other:?}",
            index + 1
        )),
    }
}

fn supply(arguments: &[ScriptValue]) -> Result<Supply, String> {
    match text(arguments, 0)?.as_str() {
        "power" => Ok(Supply::Power),
        "water" => Ok(Supply::Water),
        "phone" => Ok(Supply::Phone),
        other => Err(format!(
            "argument 1 should be \"power\", \"water\" or \"phone\", not \"{other}\""
        )),
    }
}

/// The same without line breaks and the like, so that one line of a mod
/// cannot pass for several.
fn one_line(arguments: &[ScriptValue]) -> Result<String, String> {
    let line = text(arguments, 0)?;
    Ok(line.replace(char::is_control, " "))
}

impl Host<'_> {
    fn player(&self) -> Result<&Player, String> {
        self.peer
            .and_then(|peer| self.server.players.get(&peer))
            .ok_or_else(|| "there is no player yet".to_owned())
    }

    fn player_mut(&mut self) -> Result<&mut Player, String> {
        self.peer
            .and_then(|peer| self.server.players.get_mut(&peer))
            .ok_or_else(|| "there is no player yet".to_owned())
    }
}

/// A value that may be kept, out of a call's second argument.
fn keepable(arguments: &[ScriptValue]) -> Result<ScriptValue, String> {
    match arguments.get(1) {
        Some(value @ (ScriptValue::Bool(_) | ScriptValue::Int(_) | ScriptValue::Float(_))) => {
            Ok(value.clone())
        }
        Some(ScriptValue::Text(_)) => Ok(ScriptValue::Text(text(arguments, 1)?)),
        other => Err(format!("{other:?} cannot be kept")),
    }
}

/// Keeps a value under a name, unless too many are kept there already.
fn keep_in(
    kept: &mut std::collections::BTreeMap<String, ScriptValue>,
    arguments: &[ScriptValue],
) -> Result<ScriptValue, String> {
    let name = text(arguments, 0)?;
    let value = keepable(arguments)?;
    if kept.len() >= MOST_KEPT && !kept.contains_key(&name) {
        return Err(format!("a script keeps at most {MOST_KEPT} values"));
    }
    kept.insert(name, value);
    Ok(ScriptValue::Unit)
}

impl Host<'_> {
    /// Shows a player a line for a few seconds.
    fn say(&mut self, peer: Option<PeerId>, line: String) {
        let until = self.seconds + SAID_FOR_S;
        for (who, player) in &mut self.server.players {
            if peer.is_none_or(|peer| peer == *who) {
                player.said = Some((line.clone(), until));
            }
        }
    }

    /// What a mod's script calls that a scenario's does not, or that is not
    /// the same for it. `None` for a function that is the same for both.
    fn call_for_mod(
        &mut self,
        function: &str,
        arguments: &[ScriptValue],
    ) -> Result<Option<ScriptValue>, String> {
        use ScriptValue::{Bool, Float, Int, Text, Unit};
        let Caller::Mod { index, who, name } = &self.caller else {
            return Ok(None);
        };
        let (index, who) = (*index, *who);
        // What the operations of a script are does not say what the world
        // does for them.
        self.asks_left = (self.asks_left.checked_sub(1))
            .ok_or("the script calls too many functions of the world at once")?;
        let gone = || "the mod is not here".to_owned();
        let loaded = self.server.mods.loaded.get_mut(index).ok_or_else(gone)?;
        if let Some(permission) = permission_for(function)
            && !loaded.it.may.contains(&permission)
        {
            return Err(format!(
                "the mod has to say \"may {}\" for this",
                permission.word()
            ));
        }
        if OF_SCENARIOS.contains(&function) {
            return Err("only the script of a scenario has steps".to_owned());
        }
        let title = &loaded.it.title;
        Ok(Some(match function {
            "name" => Text(name.clone()),
            "players" => Int(self.server.players.len() as i64),
            // Who speaks is always said, so that no mod can pass for the
            // game itself.
            "say" => {
                let line = format!("{title}: {}", one_line(arguments)?);
                self.player()?;
                self.say(self.peer, line);
                Unit
            }
            "tell_all" => {
                let line = format!("{title}: {}", one_line(arguments)?);
                self.say(None, line);
                Unit
            }
            "log" => {
                let line = format!("{}: {}", loaded.it.id, one_line(arguments)?);
                if loaded.may_log() {
                    self.telemetry.log(Severity::Info, "mods", &line);
                }
                Unit
            }
            "metres_to" => {
                let wanted = text(arguments, 0)?;
                let places = &loaded.it.things.places;
                let (latitude, longitude) = places
                    .iter()
                    .find(|place| place.name == wanted)
                    .map(|place| place.at_deg)
                    .ok_or_else(|| format!("the mod has no place called {wanted:?}"))?;
                let here = self.player()?.place;
                let there = Geodetic::from_degrees(latitude, longitude, here.height_m);
                Float(here.to_ecef().distance(there.to_ecef()))
            }
            "take" => {
                let item = text(arguments, 0)?;
                Bool(self.player_mut()?.inventory.remove(&item, 1).is_ok())
            }
            "send_to" => {
                let (latitude, longitude) = (number(arguments, 0)?, number(arguments, 1)?);
                if !(-85.0..=85.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
                    return Err("there is no such place".to_owned());
                }
                let peer = self.peer;
                Bool(peer.is_some_and(|peer| self.server.send_player(peer, latitude, longitude)))
            }
            "play_sound" => {
                let file = text(arguments, 0)?;
                let sound = loaded.sound(&file, None, 1.0)?;
                let sound = self.peer.zip(sound);
                let is_played = sound.is_some();
                self.server.mods.sounds.extend(sound);
                Bool(is_played)
            }
            "play_sound_at" => {
                let (wanted, file) = (text(arguments, 0)?, text(arguments, 1)?);
                let within_m = number(arguments, 2)?;
                let places = &loaded.it.things.places;
                let place = places.iter().position(|place| place.name == wanted);
                let place =
                    place.ok_or_else(|| format!("the mod has no place called {wanted:?}"))?;
                let at_deg = places.get(place).map_or((0.0, 0.0), |place| place.at_deg);
                let Some(sound) = loaded.sound(&file, Some(place), within_m)? else {
                    return Ok(Some(Bool(false)));
                };
                for (peer, player) in &self.server.players {
                    let here = player.place;
                    let there = Geodetic::from_degrees(at_deg.0, at_deg.1, here.height_m);
                    if here.to_ecef().distance(there.to_ecef()) <= within_m {
                        self.server.mods.sounds.push((*peer, sound.clone()));
                    }
                }
                Bool(true)
            }
            "random" => Float(self.server.mods.random.next_f64()),
            "keep" => {
                let kept = loaded
                    .kept_for(who)
                    .ok_or("the mod remembers too many players already")?;
                keep_in(kept, arguments)?
            }
            "kept" => {
                let wanted = text(arguments, 0)?;
                let kept = loaded.kept_for(who);
                kept.and_then(|kept| kept.get(&wanted).cloned())
                    .unwrap_or(Unit)
            }
            "keep_for_all" => keep_in(&mut loaded.kept_for_all, arguments)?,
            "kept_for_all" => {
                let wanted = text(arguments, 0)?;
                loaded.kept_for_all.get(&wanted).cloned().unwrap_or(Unit)
            }
            _ => return self.call_for_events(function, arguments, (index, who)),
        }))
    }

    /// The functions of a mod about its events and its panels.
    fn call_for_events(
        &mut self,
        function: &str,
        arguments: &[ScriptValue],
        (index, who): (usize, u64),
    ) -> Result<Option<ScriptValue>, String> {
        use ScriptValue::{Bool, Unit};
        let peer = self.peer.ok_or("there is no player yet");
        let server = &mut *self.server;
        Ok(Some(match function {
            "begin_event" => Bool(server.begin_event(index, &text(arguments, 0)?, self.seconds)?),
            "end_event" => Bool(server.end_event(index, &text(arguments, 0)?)?),
            "going_on" => Bool(server.is_event_on(index, &text(arguments, 0)?)?),
            "raise" => {
                let value = keepable(arguments)?;
                Bool(server.raise(index, peer?, one_line(arguments)?, value))
            }
            "show_panel" => Bool(server.show_panel(index, peer?, &text(arguments, 0)?)?),
            "close_panel" => {
                server.close_panel(index, peer?);
                Unit
            }
            "set_words" => {
                let [panel, part, words] = [0, 1, 2].map(|at| text(arguments, at));
                server.set_words((index, who), (&panel?, &part?, &words?))?;
                Unit
            }
            "show_board" => {
                server.show_board(index, peer?, &text(arguments, 0)?);
                Unit
            }
            _ => return Ok(None),
        }))
    }
}

impl ScriptHost for Host<'_> {
    fn call_host(
        &mut self,
        function: &str,
        arguments: &[ScriptValue],
    ) -> Result<ScriptValue, String> {
        use ScriptValue::{Bool, Float, Int, Text, Unit};
        if let Some(answer) = self.call_for_mod(function, arguments)? {
            return Ok(answer);
        }
        let weather = self.server.weather;
        Ok(match function {
            "log" => {
                let line = text(arguments, 0)?;
                self.telemetry
                    .log(Severity::Info, "play", &format!("script: {line}"));
                Unit
            }
            "say" => {
                let line = text(arguments, 0)?;
                self.player()?;
                self.say(self.peer, line);
                Unit
            }
            "seconds" => Float(self.seconds),
            "hour" => Float(self.server.hour(self.seconds)),
            "set_hour" => {
                let hour = number(arguments, 0)?;
                let ahead = (hour - self.server.hour(self.seconds)).rem_euclid(24.0);
                self.server.config.start_time = WorldTime::from_unix_seconds(
                    self.server.config.start_time.unix_seconds + ahead * 3_600.0,
                );
                Unit
            }
            "weather" => Text(weather.kind.words().to_owned()),
            "set_weather" => {
                let words = text(arguments, 0)?;
                let kind = if words.is_empty() {
                    None
                } else {
                    Some(
                        WeatherKind::from_words(&words)
                            .ok_or_else(|| format!("there is no weather called {words:?}"))?,
                    )
                };
                self.server.weather_model.hold(kind);
                Unit
            }
            "light_fire" => {
                let within_m = number(arguments, 0)?.clamp(0.0, 200.0);
                let at = self.player()?.place;
                Bool(self.server.light_nearest_tree(at, within_m).is_some())
            }
            "fires" => Int(self.server.fires().0 as i64),
            "quake" => {
                let magnitude = number(arguments, 0)?;
                Bool(self.server.quakes.ask(magnitude))
            }
            "landslide" => Bool(self.server.slides.ask()),
            "break_bridge" => {
                let within_m = number(arguments, 0)?.clamp(0.0, 300.0);
                let at = self.player()?.place;
                Bool(self.server.bridges.ask(at, within_m))
            }
            "shaking" => Float(self.server.quakes.shaking_m_s()),
            "surge" => {
                let metres = number(arguments, 0)?;
                Bool(self.server.surges.ask(metres))
            }
            "tsunami" => {
                let metres = number(arguments, 0)?;
                Bool(self.server.surges.ask_tsunami(metres, 0.0))
            }
            "waterspout" => {
                let metres = number(arguments, 0)?;
                Bool(self.server.waterspouts.ask(metres))
            }
            "waterspouts" => Int(self.server.waterspouts.now.len() as i64),
            "flood" => Float(self.server.surges.rise_m()),
            "cut_power" => {
                let seconds = number(arguments, 0)?;
                Bool(self.server.power.ask(seconds))
            }
            "fail_quarter" => {
                let supply = supply(arguments)?;
                let place = self.player()?.place;
                Bool(self.server.asks_to_fail(place, supply))
            }
            "quarter_has" => {
                let supply = supply(arguments)?;
                let place = self.player()?.place;
                Bool(match supply {
                    Supply::Power => self.server.has_power_at(place),
                    Supply::Water => self.server.has_water_at(place),
                    Supply::Phone => self.server.has_masts_at(place),
                })
            }
            "burst_main" => Bool(self.server.water_mains.ask(0.0)),
            "leak_gas" => Bool(self.server.gas.ask(0.0)),
            "light_gas" => Bool(self.server.gas.light()),
            "burn_car" => Bool(self.server.car_fires.ask()),
            "power" => {
                let place = self.player().map(|player| player.place);
                Bool(place.map_or(self.server.power.is_on(), |at| self.server.has_power_at(at)))
            }
            "rain" => Float(weather.rain_mm_h),
            "wind" => Float(weather.wind_speed_m_s()),
            "temperature" => Float(weather.temperature_c),
            "activity" => {
                let player = self.player()?;
                Text(self.server.activity(player).words().to_owned())
            }
            "speed" => Float(f64::from(self.player()?.speed_m_s)),
            "height" => Float(f64::from(self.player()?.above_m)),
            "health" => {
                let full = self.server.character_rules.health.max(1.0);
                Float(self.player()?.character.health / full)
            }
            "latitude" => Float(self.player()?.place.latitude_rad.to_degrees()),
            "longitude" => Float(self.player()?.place.longitude_rad.to_degrees()),
            "distance_to" => {
                let (latitude, longitude) = (number(arguments, 0)?, number(arguments, 1)?);
                let here = self.player()?.place;
                let there = Geodetic::from_degrees(latitude, longitude, here.height_m);
                Float(here.to_ecef().distance(there.to_ecef()))
            }
            "money" => Int(self.player()?.inventory.money_cents),
            "give_money" => {
                let cents = number(arguments, 0)?.round() as i64;
                let inventory = &mut self.player_mut()?.inventory;
                inventory.money_cents = inventory.money_cents.saturating_add(cents).max(0);
                Unit
            }
            "count" => {
                let item = text(arguments, 0)?;
                Int(i64::from(self.player()?.inventory.count(&item)))
            }
            "has" => {
                let item = text(arguments, 0)?;
                Bool(self.player()?.inventory.count(&item) > 0)
            }
            "give" => {
                let item = text(arguments, 0)?;
                let peer = self.peer;
                let server = &mut *self.server;
                let player = peer
                    .and_then(|peer| server.players.get_mut(&peer))
                    .ok_or_else(|| "there is no player yet".to_owned())?;
                Bool(
                    player
                        .inventory
                        .add(&item, 1, &server.town.catalogue)
                        .is_ok(),
                )
            }
            "keep" => keep_in(&mut self.player_mut()?.kept, arguments)?,
            "kept" => {
                let name = text(arguments, 0)?;
                self.player()?.kept.get(&name).cloned().unwrap_or(Unit)
            }
            "step" => Int(self
                .player()?
                .runner
                .current_step()
                .map_or(0, |step| step as i64 + 1)),
            "clock" => Float(self.player()?.runner.clock_s()),
            "fail" => {
                let reason = text(arguments, 0)?;
                let player = self.player_mut()?;
                let failed = player.runner.fail(&reason);
                player.news.extend(failed);
                Unit
            }
            "people" => Int(self.server.people_places().len() as i64),
            "cars" => Int(self.server.traffic_count() as i64),
            other => return Err(format!("there is no host function called {other:?}")),
        })
    }
}

impl PlayServer {
    /// Calls a function of the scenario's script for a player, if the
    /// script has it. A failure is written to the log once and the call
    /// counts as returning nothing.
    fn call_script(
        &mut self,
        function: &str,
        arguments: &[ScriptValue],
        peer: Option<PeerId>,
        context: &mut ServerContext<'_>,
    ) -> Option<ScriptValue> {
        let handle = self.script.handle?;
        let ports = &mut *context.ports;
        if !ports.script.has_function(handle, function) {
            return None;
        }
        let seconds = context.clock.simulated_seconds();
        let mut host = Host {
            server: self,
            peer,
            seconds,
            telemetry: &mut *ports.telemetry,
            caller: Caller::Scenario,
            asks_left: 0,
        };
        match ports
            .script
            .call(handle, function, arguments, &mut host, OPERATION_BUDGET)
        {
            Ok(value) => Some(value),
            Err(error) => {
                if !self.script.failed {
                    self.script.failed = true;
                    ports.telemetry.log(
                        Severity::Warning,
                        "play",
                        &format!("the scenario's script failed in {function}: {error}"),
                    );
                }
                None
            }
        }
    }

    /// Tells the script that the scenario is back at its first step for a
    /// player.
    pub(super) fn tell_script_again(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        self.call_script("again", &[], Some(peer), context);
    }

    /// Loads the scenario's script on the first tick, and from then on
    /// calls its functions as the session goes.
    pub(super) fn step_script(&mut self, context: &mut ServerContext<'_>) {
        if !self.script.tried {
            self.script.tried = true;
            let source = self.config.scenario.script.clone();
            if source.is_empty() {
                return;
            }
            if !context.ports.script.capabilities().executes {
                context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    "the scenario has a script and this server cannot run scripts",
                );
                return;
            }
            match context.ports.script.load(&self.config.scenario.id, &source) {
                Ok(handle) => self.script.handle = Some(handle),
                Err(error) => context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!("the scenario's script was not loaded: {error}"),
                ),
            }
        }
        if self.script.handle.is_none() {
            return;
        }
        self.script.ticks += 1;
        let first = self
            .players
            .iter()
            .find(|(_, player)| player.world_known && player.chosen.is_none())
            .map(|(peer, _)| *peer);
        let Some(first) = first else {
            return;
        };
        if !self.script.started {
            self.script.started = true;
            self.call_script("start", &[], Some(first), context);
        }
        let second = context.clock.simulated_seconds().floor() as u64;
        if second > self.script.second {
            self.script.second = second;
            self.call_script(
                "tick",
                &[ScriptValue::Int(second as i64)],
                Some(first),
                context,
            );
        }

        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            // Whoever follows a challenge of their own is no part of what the script tells.
            let player = self.players.get(&peer);
            let Some(player) = player.filter(|player| player.chosen.is_none()) else {
                continue;
            };
            let now = player.runner.current_step();
            let total = player.runner.scenario().steps.len();
            let before = player.script_step;
            let function = player.runner.script_function().map(str::to_owned);
            if before != now {
                // Every step from the last one seen up to this one is done.
                let from = before.unwrap_or(total);
                let to = now.unwrap_or(total);
                for done in from..to {
                    self.call_script(
                        "step_done",
                        &[ScriptValue::Int(done as i64 + 1)],
                        Some(peer),
                        context,
                    );
                }
                if now.is_none() && total > 0 {
                    self.call_script("finished", &[], Some(peer), context);
                }
                if let Some(player) = self.players.get_mut(&peer) {
                    player.script_step = now;
                }
            }
            let done = match function {
                Some(function) if self.script.ticks.is_multiple_of(ASK_EVERY_TICKS) => matches!(
                    self.call_script(&function, &[], Some(peer), context),
                    Some(ScriptValue::Bool(true))
                ),
                _ => false,
            };
            if let Some(player) = self.players.get_mut(&peer) {
                player.script_done = done;
            }
        }
    }
}
