//! The phone in a player's pocket: the weather to come, the tide and the sky, the
//! last messages, a cab to somewhere else, the car you left, and a way out for
//! whoever is stuck.
//!
//! A ride in a cab is not driven: the player waits for it, pays, and gets out where
//! they wanted to go.

use super::PlayServer;
use super::eclipses::{eclipse_ahead, eclipse_words};
use super::fetch::Fetch;
use super::open_ground::Room;
use super::town::{Panel, apart};
use super::weather::clock_text;
use crate::ServerContext;
use ow_character::{Character, Mode};
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::NetId;
use ow_sky::{WorldTime, moon, sun_elevation_rad};
use std::collections::VecDeque;

/// How many messages a phone keeps.
const MESSAGES: usize = 6;
/// The hours ahead the weather is told for.
const HOURS_AHEAD: [f64; 5] = [3.0, 6.0, 12.0, 24.0, 48.0];
/// How far ahead and in what steps high and low water, sunrise and sunset are looked
/// for, in seconds.
const LOOKS_AHEAD_S: f64 = 26.0 * 3_600.0;
const LOOKS_EVERY_S: f64 = 300.0;
/// Where the sun is as it rises and sets, in radians: its upper edge, seen through
/// the air.
const RISES_AT_RAD: f64 = -0.014_5;
/// The most places a cab offers.
const MOST_STOPS: usize = 8;
/// A place nearer than this is walked to, in metres.
const WALKED_M: f64 = 250.0;
/// How much room someone who gets out needs, in metres, and how far from where they
/// asked for they are set down at most.
const ROOM_M: f64 = 1.0;
const SET_DOWN_WITHIN_M: f64 = 60.0;
/// What a phone says that cannot reach a mast.
const NO_SIGNAL: &str = "There is no signal.";
/// How long what the phone says is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;

/// Somewhere a cab goes.
#[derive(Debug, Clone, PartialEq)]
pub struct CabStop {
    /// What it is called.
    pub name: String,
    /// Where it is; the height does not matter.
    pub place: Geodetic,
    /// The way someone who gets out faces, in radians clockwise from north.
    pub heading_rad: f64,
}

/// What a phone shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Home,
    Weather,
    Sky,
    Cab,
    Messages,
}

/// A cab a player has called.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cab {
    /// It comes in so many seconds and goes to this of the stops, for so many cents.
    Coming { left_s: f64, to: usize, cents: i64 },
    /// It is there, and the player gets out as soon as the ground is.
    There { to: usize, cents: i64 },
}

/// A player's phone.
#[derive(Debug, Clone, Default)]
pub(super) struct Phone {
    /// The last messages, newest last, with the time of day each came.
    messages: VecDeque<(String, String)>,
    cab: Option<Cab>,
    /// The car its owner drove last.
    pub(super) drove: Option<NetId>,
    /// That car on its way to them, if they sent for it.
    pub(super) fetch: Option<Fetch>,
}

/// The first moment within reach that something `goes` on after `now`: when a value
/// passes from one side to the other.
fn turns(now: WorldTime, is_so: impl Fn(WorldTime) -> bool) -> Option<WorldTime> {
    let steps = (LOOKS_AHEAD_S / LOOKS_EVERY_S) as u32;
    let at = |step: u32| now.plus_seconds(f64::from(step) * LOOKS_EVERY_S);
    (0..steps)
        .find(|step| !is_so(at(*step)) && is_so(at(step + 1)))
        .map(|step| at(step + 1))
}

/// What the moon looks like.
fn moon_words(lit_share: f64, is_waxing: bool) -> &'static str {
    match (lit_share, is_waxing) {
        (lit, _) if lit < 0.03 => "a new moon",
        (lit, _) if lit > 0.97 => "a full moon",
        (lit, true) if lit < 0.4 => "a waxing crescent moon",
        (lit, false) if lit < 0.4 => "a waning crescent moon",
        (lit, true) if lit < 0.6 => "a moon in its first quarter",
        (lit, false) if lit < 0.6 => "a moon in its last quarter",
        (_, true) => "a waxing moon",
        (_, false) => "a waning moon",
    }
}

impl PlayServer {
    /// Takes the phone out or puts it away.
    pub(super) fn phone_pressed(&mut self, peer: PeerId) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = match player.panel {
                Panel::Phone { .. } => Panel::Closed,
                _ => Panel::Phone {
                    page: Page::Home,
                    said: String::new(),
                },
            };
        }
    }

    /// The places a cab goes to from a place: what each is called, which of the stops
    /// it is and what the ride costs in cents, nearest first.
    fn cab_offers(&self, from: Geodetic) -> Vec<(&str, usize, i64)> {
        if self.cab_rules.enabled < 0.5 {
            return Vec::new();
        }
        let here = |place: Geodetic| {
            self.config
                .area
                .is_none_or(|area| area.contains(place.latitude_rad, place.longitude_rad))
        };
        let mut offers: Vec<(f64, &CabStop, usize)> = self
            .config
            .cab_stops
            .iter()
            .enumerate()
            .filter(|(_, stop)| here(stop.place))
            .map(|(index, stop)| (apart(from, stop.place).0, stop, index))
            .filter(|(away_m, ..)| *away_m > WALKED_M)
            .collect();
        offers.sort_by(|a, b| a.0.total_cmp(&b.0));
        offers
            .into_iter()
            .take(MOST_STOPS)
            .map(|(away_m, stop, index)| {
                let cents = self.cab_rules.fare_cents(away_m);
                (stop.name.as_str(), index, cents)
            })
            .collect()
    }

    /// The lines of a phone.
    pub(super) fn phone_lines(
        &self,
        player: &super::Player,
        page: Page,
        said: &str,
        seconds: f64,
    ) -> Vec<String> {
        let now = self.world_time(seconds);
        let clock = |at: WorldTime| clock_text(self.weather_model.local_hour(at));
        let has_signal = self.masts.has_signal(&self.signal_rules);
        let mut heading = format!("Phone, {}", clock(now));
        if !has_signal {
            heading.push_str(", no signal");
        }
        let mut lines = vec![heading, said.to_owned()];
        match page {
            Page::Home => {
                lines.extend(
                    [
                        "1 Weather",
                        "2 Sun, moon and tides",
                        "3 Call a cab",
                        "4 Messages",
                        "5 Have my car brought",
                        "6 I am stuck",
                    ]
                    .map(str::to_owned),
                );
            }
            Page::Weather | Page::Cab if !has_signal => lines.push(NO_SIGNAL.to_owned()),
            Page::Weather => {
                lines.push(format!("Now: {}", self.weather.kind.words()));
                for hours in HOURS_AHEAD {
                    let at = now.plus_seconds(hours * 3_600.0);
                    let words = self.weather_model.kind(at).words();
                    let day = if hours < 24.0 {
                        String::new()
                    } else {
                        format!(", {hours:.0} hours from now")
                    };
                    lines.push(format!("{}{day}: {words}", clock(at)));
                }
            }
            Page::Sky => {
                let is_up = |at| sun_elevation_rad(at, player.place) > RISES_AT_RAD;
                let level_m =
                    |at: WorldTime| self.swell.tide.level_at_julian_day_m(at.julian_day());
                let rises = |at: WorldTime| level_m(at.plus_seconds(LOOKS_EVERY_S)) > level_m(at);
                for (what, at) in [
                    ("Sunrise", turns(now, is_up)),
                    ("Sunset", turns(now, |at| !is_up(at))),
                ] {
                    lines.extend(at.map(|at| format!("{what} at {}", clock(at))));
                }
                let moon = moon(now);
                lines.push(format!(
                    "Tonight {}",
                    moon_words(moon.lit_share, moon.is_waxing)
                ));
                lines.extend(
                    eclipse_ahead(now, player.place)
                        .map(|(kind, at, share)| eclipse_words(kind, &clock(at), share)),
                );
                for (what, at) in [
                    ("High", turns(now, |at| !rises(at))),
                    ("Low", turns(now, rises)),
                ] {
                    lines.extend(
                        at.map(|at| format!("{what} tide at {}, {:.1} m", clock(at), level_m(at))),
                    );
                }
            }
            Page::Cab => {
                let offers = self.cab_offers(player.place);
                if offers.is_empty() {
                    lines.push("No cabs go from here.".to_owned());
                }
                lines.extend(offers.iter().enumerate().map(|(line, (name, _, cents))| {
                    format!("{} {name}, {}", line + 1, money_text(*cents))
                }));
            }
            Page::Messages => {
                if player.phone.messages.is_empty() {
                    lines.push("No messages.".to_owned());
                }
                lines.extend(
                    player
                        .phone
                        .messages
                        .iter()
                        .rev()
                        .map(|(at, words)| format!("{at}  {words}")),
                );
            }
        }
        lines.push(if page == Page::Home {
            "0 Put it away".to_owned()
        } else {
            "9 Back".to_owned()
        });
        lines
    }

    /// Acts on a line chosen on a phone.
    pub(super) fn choose_on_phone(
        &mut self,
        peer: PeerId,
        page: Page,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(place) = self.players.get(&peer).map(|player| player.place) else {
            return;
        };
        let offer = self
            .cab_offers(place)
            .get(line)
            .map(|(name, to, cents)| ((*name).to_owned(), *to, *cents));
        let has_signal = self.masts.has_signal(&self.signal_rules);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let (page, said) = match (page, line) {
            (Page::Home, 0) => (Page::Weather, String::new()),
            (Page::Home, 1) => (Page::Sky, String::new()),
            (Page::Home, 2) => (Page::Cab, String::new()),
            (Page::Home, 3) => (Page::Messages, String::new()),
            (Page::Home, 4) if !has_signal => (page, NO_SIGNAL.to_owned()),
            (Page::Cab, _) if !has_signal && line != 8 => (page, String::new()),
            (Page::Home, 4) => {
                let seconds = context.clock.simulated_seconds();
                let Err(why) = self.send_for_car(peer, seconds) else {
                    return;
                };
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Phone { page, said: why };
                }
                return;
            }
            (Page::Home, 5) => {
                let Err(why) = self.ask_to_be_freed(peer, context.clock.simulated_seconds()) else {
                    return;
                };
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Phone { page, said: why };
                }
                return;
            }
            (_, 8) => (Page::Home, String::new()),
            (Page::Cab, _) => match offer {
                None => (page, String::new()),
                Some((_, _, cents)) if player.inventory.money_cents < cents => (
                    page,
                    format!("That is {}. You are short.", money_text(cents)),
                ),
                Some(_) if !may_get_in(player) => {
                    (page, "Wait for it on your own two feet.".to_owned())
                }
                Some((name, to, cents)) => {
                    let left_s = self.cab_rules.comes_after_s.max(0.0);
                    player.phone.cab = Some(Cab::Coming { left_s, to, cents });
                    player.panel = Panel::Closed;
                    player.said = Some((
                        format!("A cab to {name} is on its way to you."),
                        context.clock.simulated_seconds() + TOLD_FOR_S,
                    ));
                    return;
                }
            },
            _ => (page, String::new()),
        };
        player.panel = Panel::Phone { page, said };
    }

    /// One tick of the phones: messages are kept, and cabs come and go.
    pub(super) fn step_phones(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.masts.step(dt, self.power.is_on());
        let seconds = context.clock.simulated_seconds();
        let clock = clock_text(self.hour(seconds));
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if let Some((words, _)) = &player.said
                && player.phone.messages.back().map(|(_, last)| last) != Some(words)
            {
                let words = words.clone();
                player.phone.messages.push_back((clock.clone(), words));
                if player.phone.messages.len() > MESSAGES {
                    player.phone.messages.pop_front();
                }
            }
            match player.phone.cab {
                None => {}
                Some(Cab::Coming { left_s, to, cents }) if left_s > dt => {
                    let left_s = left_s - dt;
                    player.phone.cab = Some(Cab::Coming { left_s, to, cents });
                }
                Some(Cab::Coming { to, cents, .. }) => {
                    player.phone.cab = None;
                    let stop = self.config.cab_stops.get(to);
                    let Some(stop) = stop.filter(|_| may_get_in(player)) else {
                        let words = "The cab did not find you and drove off.".to_owned();
                        player.said = Some((words, seconds + TOLD_FOR_S));
                        continue;
                    };
                    let health = player.character.health;
                    player.character =
                        Character::new(DVec3::ZERO, stop.heading_rad, &self.character_rules);
                    player.character.health = health;
                    player.place = stop.place;
                    // Put there once the ground is.
                    player.world_known = false;
                    player.phone.cab = Some(Cab::There { to, cents });
                }
                Some(Cab::There { to, cents }) if player.world_known => {
                    let Some(stop) = self.config.cab_stops.get(to).cloned() else {
                        player.phone.cab = None;
                        continue;
                    };
                    match self.room_near(stop.place, ROOM_M) {
                        Room::Unknown => {}
                        room => self.gets_out_of_cab(peer, &stop, (room, cents), context),
                    }
                }
                Some(Cab::There { .. }) => {}
            }
        }
    }

    /// Sets a player down at a stop, out of the way of the traffic, and takes the
    /// fare.
    fn gets_out_of_cab(
        &mut self,
        peer: PeerId,
        stop: &CabStop,
        (room, cents): (Room, i64),
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if let Room::At(place) = room
            && apart(place, stop.place).0 < SET_DOWN_WITHIN_M
        {
            player.place = place;
        }
        player.phone.cab = None;
        player.inventory.money_cents -= cents.min(player.inventory.money_cents);
        let fare = money_text(cents);
        player.said = Some((
            format!("{}. That was {fare}. Have a good one.", stop.name),
            context.clock.simulated_seconds() + TOLD_FOR_S,
        ));
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a cab took a player to {} for {fare}", stop.name),
        );
    }
}

/// Whether a player stands where a cab can pick them up, with empty hands.
fn may_get_in(player: &super::Player) -> bool {
    player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && player.lifts.is_none()
        && player.holds.is_none()
        && !player.is_carried()
        && !player.composure.is_down()
        && player.character.is_alive()
        && player.character.mode == Mode::OnFoot
}
