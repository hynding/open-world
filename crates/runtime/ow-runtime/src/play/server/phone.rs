//! The phone in a player's pocket: the weather to come and warnings of it, the tide and the
//! sky, the camera, the last messages, a cab to somewhere else, the car you left, and a way out for
//! whoever is stuck.
//!
//! A cab that is called comes along the roads: see [`super::cabs`]. Where no road leads the
//! ride is not driven: the player waits for it, pays, and gets out where they wanted to go.

mod people;

use super::PlayServer;
use super::cabs::Drive;
use super::eclipses::{eclipse_ahead, eclipse_words};
use super::fetch::Fetch;
use super::open_ground::Room;
use super::town::{Panel, apart};
use super::warnings::Alerts;
use crate::ServerContext;
use crate::dates::clock_text;
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{NetId, PHONE_CAMERA_LINE};
use ow_sky::{WorldTime, moon, sun_elevation_rad};
use ow_weather::AirGrade;
use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, PI};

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
/// The most places a cab offers on one page, and how many there are on each when there are more
/// of them than that, with what the line that turns the page says.
const MOST_STOPS: usize = 8;
const STOPS_A_PAGE: usize = 7;
const FARTHER_LINE: &str = "8 Farther places";
const NEARER_LINE: &str = "8 Nearer places again";
/// How much room someone who gets out needs, in metres, and how far from where they
/// asked for they are set down at most.
const ROOM_M: f64 = 1.0;
const SET_DOWN_WITHIN_M: f64 = 60.0;
/// How near a friend no cab is sent for, in metres.
const BESIDE_M: f64 = 60.0;
/// How far from a friend on a deck somebody who joins them is put, how far from the friend's
/// middle nothing of them is in the way of looking for room there, and how high up is looked,
/// in metres.
const BESIDE_ON_DECK_M: f64 = 1.3;
const CLEAR_OF_THEM_M: f64 = 0.4;
const WAIST_M: f64 = 1.0;
/// How far above the ground someone still counts as standing on it, in metres.
const ON_THE_GROUND_M: f32 = 0.5;
/// From how fast a rip current is called strong, and from how fast the tide's current along the
/// coast is told of, in metres per second.
const STRONG_RIP_M_S: f64 = 0.8;
const TELLS_STREAM_M_S: f64 = 0.02;
/// How far under the ground the roadway of a tunnel is at least, in metres.
const UNDER_ROOF_M: f64 = 3.0;
/// What a phone says that cannot reach a mast.
const NO_SIGNAL: &str = "There is no signal.";
/// The line that leads to what somebody did best.
const STUNTS_LINE: &str = "8 Your best stunts";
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
    /// Where a cab goes: the nearest places, or so many pages on.
    Cab(usize),
    Messages,
    Jobs,
    Stunts,
    /// What the player was told of late.
    Told,
    /// What goes on in the town today and in the days to come.
    WhatsOn,
    /// The people they know, and which page of them.
    People(usize),
    /// How the missions they have been through went, and which page of them.
    WhatCame(usize),
}

/// Where a cab goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum To {
    /// To this of the stops.
    Stop(usize),
    /// To a friend.
    Friend(PeerId),
}

/// A cab a player has called.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Cab {
    /// It is on the road.
    OnTheRoad(Drive),
    /// It comes in so many seconds and goes there, for so many cents.
    Coming { left_s: f64, to: To, cents: i64 },
    /// It is there, and the player gets out as soon as the ground is.
    /// `paid` is whether they have paid. Whoever has just joined and starts beside a
    /// friend gets there in the same way, for nothing.
    There { to: To, cents: i64, paid: bool },
}

/// How many things a phone keeps that its owner was told on the screen.
const MOST_TOLD: usize = 8;
/// The line that leads to the messages.
const MESSAGES_LINE: &str = "4 Messages, and what is on in town";

/// A player's phone.
#[derive(Debug, Clone, Default)]
pub(super) struct Phone {
    /// The last messages, newest last, with the time of day each came.
    messages: VecDeque<(String, String)>,
    /// What they were told on the screen, in the same way.
    told: VecDeque<(String, String)>,
    pub(super) cab: Option<Cab>,
    /// What its owner is called, as others see it: nothing if that is not known.
    owner: String,
    /// Where the player last stood on the ground, or drove over it: where a friend can
    /// be set down beside them.
    stood: Option<Geodetic>,
    /// The car its owner drove last.
    pub(super) drove: Option<NetId>,
    /// That car on its way to them, if they sent for it.
    pub(super) fetch: Option<Fetch>,
    /// What it warns of.
    pub(super) alerts: Alerts,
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
    /// Keeps what the players are told on the screen, for whoever missed it.
    pub(super) fn keep_what_was_told(&mut self, seconds: f64) {
        let at = clock_text(self.weather_model.local_hour(self.world_time(seconds)));
        for player in self.players.values_mut() {
            let Some((words, _)) = player
                .said
                .as_ref()
                .filter(|(_, until_s)| *until_s > seconds)
            else {
                continue;
            };
            let told = &mut player.phone.told;
            if words.is_empty() || told.back().is_some_and(|(_, last)| last == words) {
                continue;
            }
            told.push_back((at.clone(), words.clone()));
            if told.len() > MOST_TOLD {
                told.pop_front();
            }
        }
    }

    /// Takes the phone out or puts it away. While it rings it is answered.
    pub(super) fn phone_pressed(&mut self, peer: PeerId) {
        if self.answer_call(peer) {
            return;
        }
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
            .filter(|(away_m, ..)| *away_m > self.cab_rules.least_m)
            .collect();
        offers.sort_by(|a, b| a.0.total_cmp(&b.0));
        offers
            .into_iter()
            .map(|(away_m, stop, index)| {
                let cents = self.cab_rules.fare_cents(away_m);
                (stop.name.as_str(), index, cents)
            })
            .collect()
    }

    /// Those of so many offers that are on a page, from and up to, and the line that leads to the
    /// others, if there are any.
    fn cab_page(count: usize, turned: usize) -> (usize, usize, Option<&'static str>) {
        if count <= MOST_STOPS {
            return (0, count, None);
        }
        let from = turned * STOPS_A_PAGE;
        let to = (from + STOPS_A_PAGE).min(count);
        let leads = if to < count {
            FARTHER_LINE
        } else {
            NEARER_LINE
        };
        (from.min(to), to, Some(leads))
    }

    /// When the sea is next highest and lowest after a moment.
    pub(super) fn tides_after(&self, now: WorldTime) -> (Option<WorldTime>, Option<WorldTime>) {
        let level_m = |at: WorldTime| self.swell.tide.level_at_julian_day_m(at.julian_day());
        let rises = |at: WorldTime| level_m(at.plus_seconds(LOOKS_EVERY_S)) > level_m(at);
        (turns(now, |at| !rises(at)), turns(now, rises))
    }

    /// When the sun next sets at a place after a moment.
    pub(super) fn sunset_after(&self, now: WorldTime, place: Geodetic) -> Option<WorldTime> {
        turns(now, |at| sun_elevation_rad(at, place) <= RISES_AT_RAD)
    }

    /// What a phone says of the currents by the beaches now.
    fn current_lines(&self) -> impl Iterator<Item = &'static str> {
        let inflow = &self.surges.inflow;
        let rips = &inflow.rips;
        let runs_m_s = rips.strongest_m_s(self.swell.height_m(), &inflow.tide);
        let told = (rips.enabled >= 0.5).then_some(if runs_m_s >= STRONG_RIP_M_S {
            "Rip currents: strong now. High tide weakens them"
        } else if runs_m_s >= rips.tells_from_m_s {
            "Rip currents: some now. Low tide makes them stronger"
        } else {
            "Rip currents: weak now"
        });
        let floods_m_s = inflow.stream.floods_m_s(&inflow.tide, f64::INFINITY);
        let along = if floods_m_s > TELLS_STREAM_M_S {
            Some("The sea runs up the coast with the rising tide")
        } else if floods_m_s < -TELLS_STREAM_M_S {
            Some("The sea runs down the coast with the falling tide")
        } else {
            None
        };
        told.into_iter().chain(along)
    }

    /// What a phone says of how clean the air is where its owner stands.
    fn air_line(&self, player: &super::Player, seconds: f64) -> Option<String> {
        let (rules, weather) = (&self.air_rules, &player.weather);
        if rules.enabled < 0.5 {
            return None;
        }
        let on_road = ow_traffic::share_on_road(self.hour(seconds), self.drivers_day(seconds))
            * self.traffic.rules.density.clamp(0.0, 1.0);
        let sun_rad = sun_elevation_rad(self.world_time(seconds), player.place);
        let frame = LocalFrame::at(player.place);
        let smoke = self.burning_trees().map(|fire| {
            let to_player_m = -frame.to_local(fire.to_ecef());
            rules.smoke_of(weather, to_player_m.x, -to_player_m.z)
        });
        let index = rules.index(weather, on_road, sun_rad, smoke.sum());
        let words = AirGrade::of(index).words();
        Some(format!("The air is {words}, index {index:.0}"))
    }

    /// Whether the phone of a player has a signal: there is none under the ground.
    pub(super) fn has_signal(&self, player: &super::Player) -> bool {
        let (at, rules) = (player.place, &self.signal_rules);
        let roof_m = || self.ground.height_m(at.latitude_rad, at.longitude_rad);
        let is_deep = player.is_below()
            || self.ground.cave_floor_m(at).is_some()
            || (self.ground.has_tunnel(at.latitude_rad, at.longitude_rad)
                && roof_m().is_some_and(|roof_m| roof_m - at.height_m > UNDER_ROOF_M));
        self.has_masts_at(at) && (rules.can_fail < 0.5 || !is_deep)
    }

    /// The lines of a phone.
    pub(super) fn phone_lines(
        &self,
        (peer, player): (PeerId, &super::Player),
        page: Page,
        said: &str,
        seconds: f64,
    ) -> Vec<String> {
        let now = self.world_time(seconds);
        let clock = |at: WorldTime| clock_text(self.weather_model.local_hour(at));
        let has_signal = self.has_signal(player);
        let mut heading = format!("Phone, {}", clock(now));
        if !has_signal {
            heading.push_str(", no signal");
        }
        let said = match (said, page) {
            ("", Page::Home) => {
                let outages = self.supply_lines(player).into_iter();
                outages.chain(self.warning_lines(player, now)).next()
            }
            _ => None,
        }
        .unwrap_or_else(|| said.to_owned());
        let mut lines = vec![heading, said];
        match page {
            Page::Home => {
                lines.extend(
                    [
                        "1 Weather",
                        "2 Sun, moon and tides",
                        "3 Call a cab",
                        MESSAGES_LINE,
                        "5 Have my car brought",
                    ]
                    .map(str::to_owned),
                );
                lines.extend(self.shift_line(player).map(str::to_owned));
                lines.push(self.way_out_line(player).to_owned());
                if self.missions.has_any() {
                    lines.push("8 Jobs".to_owned());
                } else {
                    lines.push(STUNTS_LINE.to_owned());
                }
                lines.push(PHONE_CAMERA_LINE.to_owned());
            }
            Page::Weather | Page::Cab(_) if !has_signal => lines.push(NO_SIGNAL.to_owned()),
            Page::Weather => {
                lines.extend(self.warning_lines(player, now));
                lines.push(format!("Now: {}", player.weather.kind.words()));
                lines.push(format!("The sea is {:.0} C", player.weather.sea_c));
                lines.extend(self.air_line(player, seconds));
                for hours in HOURS_AHEAD {
                    let at = now.plus_seconds(hours * 3_600.0);
                    let words = self.weather_at(at, player.place).kind.words();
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
                for (what, at) in [
                    ("Sunrise", turns(now, is_up)),
                    ("Sunset", self.sunset_after(now, player.place)),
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
                let (high, low) = self.tides_after(now);
                for (what, at) in [("High", high), ("Low", low)] {
                    lines.extend(
                        at.map(|at| format!("{what} tide at {}, {:.1} m", clock(at), level_m(at))),
                    );
                }
                lines.extend(self.current_lines().map(str::to_owned));
            }
            Page::Cab(turned) => {
                let offers = self.cab_offers(player.place);
                let (from, to, others) = Self::cab_page(offers.len(), turned);
                let offers = offers.get(from..to).unwrap_or_default();
                if offers.is_empty() {
                    lines.push("No cabs go from here.".to_owned());
                }
                lines.extend(offers.iter().enumerate().map(|(line, (name, _, cents))| {
                    format!("{} {name}, {}", line + 1, money_text(*cents))
                }));
                lines.extend(others.map(str::to_owned));
            }
            Page::Jobs => {
                lines.extend(self.jobs_lines(player));
                lines.push(STUNTS_LINE.to_owned());
            }
            Page::Stunts => lines.extend(player.stunts.lines()),
            Page::Told => {
                if player.phone.told.is_empty() {
                    lines.push("Nothing yet.".to_owned());
                }
                let told = player.phone.told.iter().rev();
                lines.extend(told.map(|(at, words)| format!("{at}  {words}")));
            }
            Page::WhatsOn if !has_signal => lines.push(NO_SIGNAL.to_owned()),
            Page::WhatsOn => {
                lines.extend(self.whats_on_lines(seconds));
                lines.push("People in the street tell you the way once it is on.".to_owned());
            }
            Page::WhatCame(page) => lines.extend(self.what_came_lines(player, page)),
            Page::People(page) => lines.extend(self.people_lines(peer, player, page)),
            Page::Messages => {
                lines.push("1 What I was told".to_owned());
                lines.push("2 What is on in town".to_owned());
                lines.push("3 People I know".to_owned());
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
        let turned = match page {
            Page::Cab(turned) => turned,
            _ => 0,
        };
        let offers = self.cab_offers(place);
        let (from, to, others) = Self::cab_page(offers.len(), turned);
        let farther = match others {
            Some(FARTHER_LINE) => turned + 1,
            _ => 0,
        };
        let offer = offers
            .get(from..to)
            .and_then(|offers| offers.get(line))
            .map(|(name, to, cents)| ((*name).to_owned(), *to, *cents));
        let leads_on = others.is_some() && line == STOPS_A_PAGE;
        let has_signal = (self.players.get(&peer)).is_some_and(|player| self.has_signal(player));
        if let Page::WhatCame(was) = page
            && line != 8
        {
            let next = Page::WhatCame(self.turn_what_came(peer, was, line));
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = Panel::Phone {
                    page: next,
                    said: String::new(),
                };
            }
            return;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let (page, said) = match (page, line) {
            (Page::Home, 0) => (Page::Weather, String::new()),
            (Page::Home, 1) => (Page::Sky, String::new()),
            (Page::Home, 2) => (Page::Cab(0), String::new()),
            (Page::Home, 3) => (Page::Messages, String::new()),
            (Page::Home, 4) if !has_signal => (page, NO_SIGNAL.to_owned()),
            (Page::Cab(_), _) if !has_signal && line != 8 => (page, String::new()),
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
                self.turn_shift(peer, context.clock.simulated_seconds());
                return;
            }
            (Page::Home, 6) => {
                // Up a cliff or out at sea somebody has to come, if they can be rung.
                if has_signal && self.call_for_rescue(peer, context) {
                    return;
                }
                let Err(why) = self.ask_to_be_freed(peer, context.clock.simulated_seconds()) else {
                    return;
                };
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Phone { page, said: why };
                }
                return;
            }
            (Page::Home, 8) => {
                // The camera is in the player's own hands, and so is the client's.
                player.panel = Panel::Closed;
                return;
            }
            (Page::Home, 7) if self.missions.has_any() => (Page::Jobs, String::new()),
            (Page::Home | Page::Jobs, 7) => (Page::Stunts, String::new()),
            (Page::Messages, 0) => (Page::Told, String::new()),
            (Page::Messages, 1) => (Page::WhatsOn, String::new()),
            (Page::Messages, 2) => (Page::People(0), String::new()),
            (Page::People(page), line) if line != 8 => {
                self.choose_person(peer, page, line);
                return;
            }
            (Page::WhatCame(_), 8) => (Page::Jobs, String::new()),
            (Page::Told | Page::WhatsOn | Page::People(_), 8) => (Page::Messages, String::new()),
            (_, 8) => (Page::Home, String::new()),
            (Page::Jobs, _) => {
                self.choose_job(peer, line, context);
                return;
            }
            (Page::Cab(_), _) if leads_on => (Page::Cab(farther), String::new()),
            (Page::Cab(_), _) => match offer {
                None => (page, String::new()),
                Some((_, _, cents)) if player.inventory.money_cents < cents => (
                    page,
                    format!("That is {}. You are short.", money_text(cents)),
                ),
                Some(_) if !may_get_in(player) => {
                    (page, "Wait for it on your own two feet.".to_owned())
                }
                Some((name, to, cents)) => {
                    player.panel = Panel::Closed;
                    player.said = Some((
                        format!("A cab to {name} is on its way to you."),
                        context.clock.simulated_seconds() + TOLD_FOR_S,
                    ));
                    self.call_cab(peer, (To::Stop(to), cents), context);
                    return;
                }
            },
            _ => (page, String::new()),
        };
        player.panel = Panel::Phone { page, said };
    }

    /// One tick of the phones: messages are kept, and cabs come and go.
    pub(super) fn step_phones(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let clock = clock_text(self.hour(seconds));
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        if let Some(members) = context.world.resource::<crate::Members>() {
            for (peer, player) in &mut self.players {
                let name = members.of(*peer).map_or("", |member| &member.name);
                if player.phone.owner != name {
                    name.clone_into(&mut player.phone.owner);
                }
            }
        }
        self.go_to_friends(context);
        self.warn_of_weather(seconds);
        for peer in peers {
            let is_dry = self
                .players
                .get(&peer)
                .is_some_and(|player| self.is_dry(player.place));
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if is_dry
                && player.character.mode == Mode::OnFoot
                && player.world_known
                && !player.is_carried()
                && player.above_m < ON_THE_GROUND_M
            {
                player.phone.stood = Some(player.place);
            }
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
                    self.ride_unseen(peer, (to, cents), seconds);
                }
                Some(Cab::OnTheRoad(_)) => {}
                Some(Cab::There { to, cents, paid }) if player.world_known => {
                    let Some(stop) = self.stop_at(to) else {
                        if let Some(player) = self.players.get_mut(&peer) {
                            player.phone.cab = None;
                        }
                        continue;
                    };
                    match self.room_near(stop.place, ROOM_M) {
                        Room::Unknown => {}
                        room => self.gets_out_of_cab(peer, &stop, (room, cents, paid), context),
                    }
                }
                Some(Cab::There { .. }) => {}
            }
        }
    }

    /// The place a cab goes to, if it is still there. A friend is called by name.
    pub(super) fn stop_at(&self, to: To) -> Option<CabStop> {
        match to {
            To::Stop(index) => self.config.cab_stops.get(index).cloned(),
            To::Friend(friend) => {
                let player = self.players.get(&friend)?;
                Some(CabStop {
                    name: Some(player.phone.owner.clone()).filter(|name| !name.is_empty())?,
                    place: player.phone.stood.unwrap_or(player.place),
                    heading_rad: player.character.facing_rad,
                })
            }
        }
    }

    /// Has a player who has just joined start beside a friend.
    pub(super) fn start_beside(
        &mut self,
        peer: PeerId,
        friend: PeerId,
        context: &mut ServerContext<'_>,
    ) {
        let Some(friend_is) = self.players.get(&friend) else {
            return;
        };
        let place = friend_is.phone.stood.unwrap_or(friend_is.place);
        let on_deck = friend_is
            .phone
            .stood
            .and_then(|stood| {
                self.beside_on_deck(
                    stood,
                    friend_is.character.facing_rad,
                    &*context.ports.physics,
                )
            })
            .zip(Some(friend_is.phone.owner.clone()));
        let room = self.room_near(place, ROOM_M);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if let Some((beside, name)) = on_deck {
            // The ground under a pier is no place to look for a friend who is on it.
            player.place = beside;
            player.deck_m = Some(beside.height_m);
            is_with(player, &name, context);
            return;
        }
        // Where the friend stood may be taken by now, as by the helicopter they sit in, which
        // would be thrown over by whoever stood up inside it. The ground is mostly there.
        player.place = match room {
            Room::At(room) if apart(room, place).0 < SET_DOWN_WITHIN_M => room,
            _ => place,
        };
        player.phone.cab = Some(Cab::There {
            to: To::Friend(friend),
            cents: 0,
            paid: true,
        });
    }

    /// Room beside somebody who stands at a place well over the ground, as on a pier, and looks
    /// a way: behind them if there is any, or else to their sides. Its height is that of the
    /// deck. `None` where they stand on the ground.
    fn beside_on_deck(
        &self,
        stood: Geodetic,
        facing_rad: f64,
        physics: &dyn PhysicsPort,
    ) -> Option<Geodetic> {
        let terrain_m = self
            .ground
            .height_m(stood.latitude_rad, stood.longitude_rad)?;
        if stood.height_m <= terrain_m + super::FOOTING_STEP_M {
            return None;
        }
        let frame = LocalFrame::at(stood);
        let waist = DVec3::Y * WAIST_M;
        [PI, FRAC_PI_2, -FRAC_PI_2].into_iter().find_map(|turned| {
            let way = ow_character::heading_vector(facing_rad + turned);
            let from = frame.to_world(waist + way * CLEAR_OF_THEM_M);
            let towards = frame.direction_to_world(way).as_vec3();
            let is_free = physics
                .raycast(from, towards, BESIDE_ON_DECK_M, None)
                .is_none();
            let at = Geodetic::from_ecef(frame.to_world(way * BESIDE_ON_DECK_M));
            let deck_m = super::deck_under(physics, at, stood.height_m, terrain_m)?;
            is_free.then(|| Geodetic::new(at.latitude_rad, at.longitude_rad, deck_m))
        })
    }

    /// Sends a cab to each player who asked to be taken to a friend.
    fn go_to_friends(&mut self, context: &mut ServerContext<'_>) {
        let going = context
            .world
            .resource_mut::<crate::Groups>()
            .map(crate::Groups::take_going)
            .unwrap_or_default();
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for (peer, friend) in going {
            let has_signal = (self.players.get(&peer)).is_some_and(|it| self.has_signal(it));
            let to = To::Friend(friend);
            let Some(stop) = self.stop_at(to) else {
                continue;
            };
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let away_m = apart(player.place, stop.place).0;
            let cents = self.cab_rules.fare_cents(away_m).max(1);
            let mut comes = false;
            let words = if self.cab_rules.enabled < 0.5 {
                "No cabs go from here.".to_owned()
            } else if !has_signal {
                NO_SIGNAL.to_owned()
            } else if away_m < BESIDE_M {
                format!("{} is right here.", stop.name)
            } else if player.phone.cab.is_some() {
                "Your cab is on its way.".to_owned()
            } else if player.inventory.money_cents < cents {
                format!("That is {}. You are short.", money_text(cents))
            } else if !may_get_in(player) {
                "Wait for it on your own two feet.".to_owned()
            } else {
                comes = true;
                format!(
                    "A cab to {} is on its way to you. The ride is {}.",
                    stop.name,
                    money_text(cents)
                )
            };
            player.said = Some((words, until_s));
            if comes {
                self.call_cab(peer, (to, cents), context);
            }
        }
    }

    /// Has a cab come to a player who goes somewhere for so many cents: along the roads if
    /// one can.
    fn call_cab(&mut self, peer: PeerId, (to, cents): (To, i64), context: &mut ServerContext<'_>) {
        let unseen = Cab::Coming {
            left_s: self.cab_rules.comes_after_s.max(0.0),
            to,
            cents,
        };
        let cab = self.send_cab(peer, (to, cents), context);
        if let Some(player) = self.players.get_mut(&peer) {
            player.phone.cab = Some(cab.unwrap_or(unseen));
        }
    }

    /// Sets a player down at a stop, out of the way of the traffic, and takes the
    /// fare.
    fn gets_out_of_cab(
        &mut self,
        peer: PeerId,
        stop: &CabStop,
        (room, cents, paid): (Room, i64, bool),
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
        if cents == 0 {
            // They have just come in by an invitation, and paid for nothing.
            is_with(player, &stop.name, context);
            return;
        }
        let fare = money_text(cents);
        let words = if paid {
            format!("{}. Have a good one.", stop.name)
        } else {
            player.inventory.money_cents -= cents.min(player.inventory.money_cents);
            format!("{}. That was {fare}. Have a good one.", stop.name)
        };
        player.said = Some((words, context.clock.simulated_seconds() + TOLD_FOR_S));
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a cab took a player to {} for {fare}", stop.name),
        );
    }
}

/// Tells a player who has just come in by an invitation that they are with a friend.
fn is_with(player: &mut super::Player, name: &str, context: &mut ServerContext<'_>) {
    player.said = Some((
        format!("You are with {name}."),
        context.clock.simulated_seconds() + TOLD_FOR_S,
    ));
    context.ports.telemetry.log(
        Severity::Info,
        "play",
        &format!("a player starts beside {name}"),
    );
}

/// Whether a player stands where a cab can pick them up, with empty hands.
pub(super) fn may_get_in(player: &super::Player) -> bool {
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
