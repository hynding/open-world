//! What happens because a mod says so, and what mods' scripts are told of.
//!
//! An `event` of a mod begins by itself as its lines say, or when its script begins it. Those
//! who are near are told, and the script is called for each: `event_began(name)` as they become
//! part of it, be it at its beginning or as they come near, and `event_ended(name)`.
//!
//! With `raise` a script tells those of all mods that something happened: `heard(mod, name,
//! value)` is called in each. And `happened(what)` is called as the world does something by
//! itself: see [`HAPPENINGS`].

use super::super::{PlayServer, Player};
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_mods::{Event, Mod};
use ow_port_net::PeerId;
use ow_port_script::ScriptValue;
use ow_port_telemetry::Severity;
use ow_session::PlayerActivity;
use std::collections::{BTreeMap, BTreeSet};

/// How much a script may raise in a second.
pub(super) const RAISES_A_SECOND: u32 = 16;
/// How fast the ground moves in an earthquake that is felt, in metres per second.
const FELT_M_S: f64 = 0.01;
/// From how high over its level the sea floods what lies low, in metres.
const FLOOD_M: f64 = 0.3;
/// From how much rain it is called rain, in millimetres per hour.
const RAIN_MM_H: f64 = 0.1;
/// How much health somebody has to lose within a second to be hurt, 0 to 1.
const HURT: f64 = 0.02;

/// What `happened(what)` is called with, and when.
pub const HAPPENINGS: [(&str, &str); 12] = [
    ("fire", "something has caught fire"),
    ("fire-out", "nothing burns any more"),
    ("quake", "the ground begins to shake"),
    ("flood", "the sea comes up over its level"),
    ("flood-over", "the sea is back"),
    ("power-off", "the power goes out"),
    ("power-on", "the power is back"),
    ("rain", "it begins to rain"),
    ("rain-over", "the rain stops"),
    ("hurt", "the player has lost health"),
    ("down", "the player has died"),
    (
        "activity",
        "the player does something else than before: ask activity()",
    ),
];

/// An event that goes on.
#[derive(Debug, Clone)]
struct Going {
    /// Until which second of play.
    until_s: f64,
    /// Who is part of it.
    told: BTreeSet<PeerId>,
}

/// How the events of one mod stand, in their order.
#[derive(Debug, Clone, Default)]
pub(super) struct Events {
    /// From which second of play each may next begin by itself.
    next_s: Vec<f64>,
    going: Vec<Option<Going>>,
}

/// Something that a script raised.
#[derive(Debug, Clone)]
pub(super) struct Raised {
    for_whom: PeerId,
    from: String,
    name: String,
    value: ScriptValue,
}

/// What the world was like when it was last looked at: each of these, and for each player.
#[derive(Debug, Clone, Default)]
pub(super) struct WorldSeen {
    world: Option<[bool; 4]>,
    players: BTreeMap<PeerId, (f64, bool, PlayerActivity, bool)>,
}

impl Events {
    /// How they stand before any has begun.
    pub(super) fn of(it: &Mod) -> Self {
        Self {
            next_s: (it.events.iter())
                .map(|event| event.every_s.unwrap_or(f64::INFINITY))
                .collect(),
            going: vec![None; it.events.len()],
        }
    }

    fn is_going(&self, index: usize) -> bool {
        self.going.get(index).is_some_and(Option::is_some)
    }

    /// The numbers of those that go on.
    pub(super) fn all_going(&self) -> impl Iterator<Item = usize> {
        (0..self.going.len()).filter(|index| self.is_going(*index))
    }
}

/// The value a call passes on.
fn named(name: &str) -> ScriptValue {
    ScriptValue::Text(name.to_owned())
}

impl PlayServer {
    /// Whether a player is near enough to be part of an event of the mod `index`.
    fn is_near(&self, index: usize, event: &Event, player: &Player) -> bool {
        let Some((place, within_m)) = &event.near else {
            return true;
        };
        let places = self.mods.loaded.get(index).map(|it| &it.it.things.places);
        let place = places.and_then(|all| all.iter().find(|it| it.name == *place));
        place.is_some_and(|place| {
            let (latitude, longitude) = place.at_deg;
            let at = Geodetic::from_degrees(latitude, longitude, player.place.height_m);
            at.to_ecef().distance(player.place.to_ecef()) <= *within_m
        })
    }

    /// The number of an event of the mod `index`, or why there is none.
    fn event_number(&self, index: usize, name: &str) -> Result<usize, String> {
        let events = self.mods.loaded.get(index).map(|it| &it.it.events);
        events
            .and_then(|all| all.iter().position(|event| event.name == name))
            .ok_or_else(|| format!("the mod has no event called {name:?}"))
    }

    /// Has an event begin. Gives false if it goes on already. Players are told in the next
    /// step of the mods.
    pub(in crate::play::server) fn begin_event(
        &mut self,
        index: usize,
        name: &str,
        seconds: f64,
    ) -> Result<bool, String> {
        let number = self.event_number(index, name)?;
        let Some(loaded) = self.mods.loaded.get_mut(index) else {
            return Ok(false);
        };
        let lasts_s = (loaded.it.events.get(number)).map_or(0.0, |event| event.lasts_s);
        let Some(slot) = loaded.events.going.get_mut(number) else {
            return Ok(false);
        };
        if slot.is_some() {
            return Ok(false);
        }
        *slot = Some(Going {
            until_s: seconds + lasts_s,
            told: BTreeSet::new(),
        });
        Ok(true)
    }

    /// Has an event end before its time. Gives false if it does not go on.
    pub(in crate::play::server) fn end_event(
        &mut self,
        index: usize,
        name: &str,
    ) -> Result<bool, String> {
        let number = self.event_number(index, name)?;
        let loaded = self.mods.loaded.get_mut(index);
        let going = loaded.and_then(|it| it.events.going.get_mut(number)?.as_mut());
        Ok(going.is_some_and(|going| {
            going.until_s = f64::NEG_INFINITY;
            true
        }))
    }

    /// Whether an event goes on.
    pub(in crate::play::server) fn is_event_on(
        &self,
        index: usize,
        name: &str,
    ) -> Result<bool, String> {
        let number = self.event_number(index, name)?;
        let loaded = self.mods.loaded.get(index);
        Ok(loaded.is_some_and(|it| it.events.is_going(number)))
    }

    /// Takes down that a script raised something. Gives false if it may not this second.
    pub(in crate::play::server) fn raise(
        &mut self,
        index: usize,
        for_whom: PeerId,
        name: String,
        value: ScriptValue,
    ) -> bool {
        let Some(loaded) = self.mods.loaded.get_mut(index) else {
            return false;
        };
        if loaded.raises_left == 0 {
            return false;
        }
        loaded.raises_left -= 1;
        let from = loaded.it.id.clone();
        self.mods.raised.push(Raised {
            for_whom,
            from,
            name,
            value,
        });
        true
    }

    /// Calls what was raised since the last time in every mod that hears of such things.
    pub(super) fn tell_raised(&mut self, context: &mut ServerContext<'_>) {
        for raised in std::mem::take(&mut self.mods.raised) {
            if !self.players.contains_key(&raised.for_whom) {
                continue;
            }
            let values = [named(&raised.from), named(&raised.name), raised.value];
            for index in 0..self.mods.loaded.len() {
                self.call_mod(index, "heard", &values, raised.for_whom, context);
            }
        }
    }

    /// Has those events begin whose time has come.
    fn begin_due(&mut self, present: &[PeerId], seconds: f64) {
        for index in 0..self.mods.loaded.len() {
            let events = self.mods.loaded.get(index);
            let events = events.filter(|it| !it.stopped);
            let count = events.map_or(0, |it| it.it.events.len());
            for number in 0..count {
                let Some(loaded) = self.mods.loaded.get_mut(index) else {
                    continue;
                };
                let (Some(event), Some(next_s)) = (
                    loaded.it.events.get(number).cloned(),
                    loaded.events.next_s.get_mut(number),
                ) else {
                    continue;
                };
                let Some(every_s) = event.every_s.filter(|_| seconds >= *next_s) else {
                    continue;
                };
                *next_s = seconds + every_s;
                // Drawn whatever comes of it, so that one event does not change the chances
                // of another.
                let is_drawn = self.mods.random.next_f64() < event.chance;
                let is_weather = |it: &Player| {
                    event.weather.is_empty() || it.below.kind.words() == event.weather
                };
                let is_time = event.is_hour(self.hour(seconds));
                let is_seen = || {
                    let players = present.iter().filter_map(|peer| self.players.get(peer));
                    players
                        .into_iter()
                        .any(|it| is_weather(it) && self.is_near(index, &event, it))
                };
                if is_drawn && is_time && is_seen() {
                    // It is an event of this mod, and one that goes on is left alone.
                    let _ = self.begin_event(index, &event.name, seconds);
                }
            }
        }
    }

    /// One step of all events: `present` are the players whose ground is there. New ones
    /// `may_begin` once a second.
    pub(super) fn step_events(
        &mut self,
        present: &[PeerId],
        may_begin: bool,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        if may_begin {
            self.begin_due(present, seconds);
        }
        for index in 0..self.mods.loaded.len() {
            let going: Vec<usize> = (self.mods.loaded.get(index))
                .map(|it| it.events.all_going().collect())
                .unwrap_or_default();
            for number in going {
                self.step_event((index, number), present, seconds, context);
            }
        }
    }

    /// Tells those of an event who have become part of it, and ends it if it is over.
    fn step_event(
        &mut self,
        (index, number): (usize, usize),
        present: &[PeerId],
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(loaded) = self.mods.loaded.get(index) else {
            return;
        };
        let (Some(event), Some(Some(going))) = (
            loaded.it.events.get(number).cloned(),
            loaded.events.going.get(number).cloned(),
        ) else {
            return;
        };
        let title = loaded.it.title.clone();
        let is_cut_off = going.until_s == f64::NEG_INFINITY;
        let new: Vec<PeerId> = (present.iter().copied())
            .filter(|peer| !is_cut_off && !going.told.contains(peer))
            .filter(|peer| {
                let player = self.players.get(peer);
                player.is_some_and(|player| self.is_near(index, &event, player))
            })
            .collect();
        let is_over = seconds >= going.until_s;
        let id = loaded.it.id.clone();
        let mut tell = |what: &str| {
            let words = format!("{id}: the event {} {what}", event.name);
            context.ports.telemetry.log(Severity::Info, "mods", &words);
        };
        if going.told.is_empty() && !new.is_empty() {
            tell("begins");
        }
        if is_over && event.lasts_s > 0.0 {
            tell("is over");
        }
        let slot = self.mods.loaded.get_mut(index);
        if let Some(slot) = slot.and_then(|it| it.events.going.get_mut(number)) {
            if is_over {
                *slot = None;
            } else if let Some(going) = slot {
                going.told.extend(new.iter().copied());
            }
        }
        let words = match event.about.as_str() {
            "" => format!("{title}: {}", event.title),
            about => format!("{title}: {}. {about}", event.title),
        };
        let name = [named(&event.name)];
        for peer in &new {
            if let Some(player) = self.players.get_mut(peer) {
                let until_s = seconds + super::super::script::SAID_FOR_S;
                player.said = Some((words.clone(), until_s));
            }
            self.call_mod(index, "event_began", &name, *peer, context);
        }
        // One that is over as it begins has no end to tell of.
        if is_over && event.lasts_s > 0.0 {
            for peer in going.told.iter().filter(|peer| present.contains(peer)) {
                self.call_mod(index, "event_ended", &name, *peer, context);
            }
        }
    }

    /// Tells the scripts that want to know what has happened since the last second.
    pub(super) fn tell_happenings(&mut self, present: &[PeerId], context: &mut ServerContext<'_>) {
        if !self.mods.loaded.iter().any(|loaded| loaded.wants_to_know) {
            return;
        }
        let mut places = self.players.values().map(|player| player.place);
        let is_dark = !self.power.is_on() || places.any(|place| !self.has_power_at(place));
        let now = [
            self.fires().0 > 0,
            self.quakes.shaking_m_s() > FELT_M_S,
            self.surges.rise_m() > FLOOD_M,
            is_dark,
        ];
        let words: [[&str; 2]; 4] = [
            ["fire-out", "fire"],
            ["", "quake"],
            ["flood-over", "flood"],
            ["power-on", "power-off"],
        ];
        let before = self.mods.seen.world.replace(now).unwrap_or(now);
        let world: Vec<&str> = (now.into_iter().zip(before).zip(words))
            .filter(|((is, was), _)| is != was)
            .map(|((is, _), words)| words[usize::from(is)])
            .filter(|word| !word.is_empty())
            .collect();
        let players = &self.players;
        (self.mods.seen.players).retain(|peer, _| players.contains_key(peer));
        for peer in present {
            let Some(player) = self.players.get(peer) else {
                continue;
            };
            let full = self.character_rules.health.max(1.0);
            let now = (
                player.character.health / full,
                player.character.is_alive(),
                self.activity(player),
                player.below.rain_mm_h > RAIN_MM_H,
            );
            let mut told = world.clone();
            if let Some(was) = self.mods.seen.players.insert(*peer, now) {
                if was.1 && !now.1 {
                    told.push("down");
                } else if now.1 && was.0 - now.0 > HURT {
                    told.push("hurt");
                }
                if was.2 != now.2 {
                    told.push("activity");
                }
                if was.3 != now.3 {
                    told.push(if now.3 { "rain" } else { "rain-over" });
                }
            }
            for what in told {
                for index in 0..self.mods.loaded.len() {
                    self.call_mod(index, "happened", &[named(what)], *peer, context);
                }
            }
        }
    }
}
