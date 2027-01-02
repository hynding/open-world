//! Missions that players made and begin themselves.
//!
//! Whoever begins one is taken to its start, its people and things are put out for them, and
//! the friends who come near are on it with them as on any mission. Nobody offers it, it is
//! not kept over a session, and what it lends them it takes back once it is over. What it does
//! to the weather and the ground is done for everybody where they play, so on a server it is
//! left out of it by the rules under `missions`.

use super::{Jobs, Missions, Offer, OnMission, held_kind};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::challenges::{device_of, say, tell};
use crate::play::server::surprises::Surprise;
use crate::play::server::town::Panel;
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_scenario::{Effect, Happening, Runner, Scenario};
use ow_session::ChallengeNews;
use ow_sky::WorldTime;
use ow_weather::WeatherKind;
use std::mem::discriminant;

/// The rule `missions.made_events` from which on moderators and everybody have a mission of
/// theirs do what it does to a server's world.
const MODERATORS_MAY: f64 = 0.5;
const EVERYBODY_MAY: f64 = 1.5;
const SECONDS_IN_HOUR: f64 = 3_600.0;
/// How much nearer a waterspout begins that a mission asks for than one of the weather.
const MADE_SPOUT_SHARE: f64 = 0.4;
/// How long what a mission had happen to the world is enough for other groups whose missions have
/// the same happen, in seconds.
const SAME_AGAIN_S: f64 = 600.0;

impl Missions {
    /// What a run wants of the weather, if anything.
    pub(super) fn sky_wish(&self, index: usize) -> Option<Option<WeatherKind>> {
        let mut wishes = self.wishes.iter();
        wishes.find(|(by, _)| *by == index).map(|(_, kind)| *kind)
    }
}

impl Jobs {
    /// How many of an item somebody carries are only lent to them.
    pub(in crate::play::server) fn lent(&self, item: &str) -> u32 {
        self.lent.get(item).copied().unwrap_or(0)
    }
}

impl PlayServer {
    /// What a mission that a player made is without where they play, left out of it. Returns
    /// what they are to be told of that.
    pub(in crate::play::server) fn fit_made(
        &self,
        peer: PeerId,
        scenario: &mut Scenario,
        context: &ServerContext<'_>,
    ) -> Option<&'static str> {
        let is_own = !context.ports.net.capabilities().remote || self.host == Some(peer);
        let rules = &self.missions.rules;
        let moderates = device_of(peer, context).1;
        let for_all = is_own
            || rules.made_events > EVERYBODY_MAY
            || rules.made_events > MODERATORS_MAY && moderates;
        match scenario.leave_out(for_all, is_own || rules.made_pays >= 0.5) {
            (true, true) => {
                Some("On this server it goes on without its weather and events, and pays nothing")
            }
            (true, false) => Some("On this server it goes on without its weather and events"),
            (false, true) => Some("On this server it pays nothing"),
            (false, false) => None,
        }
    }

    /// Puts a player who is free for it on a mission that a player made. They were at
    /// `came_from` and are on their way to its start, `at`, facing `heading_rad`.
    pub(in crate::play::server) fn begin_made(
        &mut self,
        peer: PeerId,
        scenario: Scenario,
        came_from: Geodetic,
        (at, heading_rad): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let mut offer = Offer::of(scenario.clone(), None, self.run_number(peer, context));
        offer.by = Some(peer);
        offer.cast = offer.at_first(true);
        let cast = offer.cast.clone();
        let index = self.missions.put_in(offer);
        let runner = Runner::new(scenario);
        let caught_up = runner.caught_up().to_vec();
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.panel = Panel::Closed;
        player.said = None;
        player.jobs.seeks = None;
        player.jobs.ending = None;
        player.jobs.stays_out = None;
        player.jobs.on = Some(OnMission {
            index,
            runner,
            begun: true,
            news: Vec::new(),
            from: (at, heading_rad),
            cast,
            sky: None,
            came_from: Some(came_from),
            since_s: seconds,
            all: Vec::new(),
        });
        // Where it is taken up later, what came before is done, but for what is over by then.
        for effect in &caught_up {
            let is_over = matches!(
                effect,
                Effect::Pay(_)
                    | Effect::Tell(_)
                    | Effect::Happen(_)
                    | Effect::Thank(_)
                    | Effect::Wrong(_)
            );
            if !is_over {
                self.does(peer, peer, index, (effect, false), seconds);
            }
        }
        let sky = self.missions.sky_wish(index);
        let cast = self.missions.offers.get(index).map(|it| it.cast.clone());
        let on = self
            .players
            .get_mut(&peer)
            .and_then(|it| it.jobs.on.as_mut());
        if let (Some(on), Some(cast)) = (on, cast) {
            on.sky = sky;
            on.cast = cast;
        }
    }

    /// Whether the mission a player is on is one that a player made.
    fn is_on_made(&self, peer: PeerId) -> bool {
        let player = self.players.get(&peer);
        let on = player.and_then(|player| self.on_mission(player));
        on.and_then(|on| self.missions.offers.get(on.index))
            .is_some_and(|offer| offer.giver.is_none())
    }

    /// Has a player leave the mission they are on if a player made it, and go back to where
    /// they came from if they have not got to its start. Returns whether there was one.
    pub(in crate::play::server) fn leave_made(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if !self.is_on_made(peer) {
            return false;
        }
        let player = self.players.get(&peer);
        let came_from = player.and_then(|player| {
            let on = player.jobs.on.as_ref()?;
            on.came_from.filter(|_| !player.world_known)
        });
        self.drop_mission(peer, context);
        if let (Some(from), Some(player)) = (came_from, self.players.get_mut(&peer)) {
            player.aloft_m = None;
            player.deck_m = Some(from.height_m);
            let heading_rad = player.character.facing_rad;
            self.put_at(peer, from, heading_rad);
        }
        true
    }

    /// Does what a mission does to the world that everybody shares. Where another group has it
    /// otherwise already, they have to take it as it is.
    pub(super) fn stirs_world(&mut self, index: usize, effect: &Effect, seconds: f64) {
        match effect {
            Effect::Weather(kind) => self.wish_sky(index, *kind),
            Effect::Hour(hour) => {
                let offers = self.missions.offers.iter().enumerate();
                let mut others = offers.filter(|(other, _)| *other != index);
                if others.any(|(_, it)| it.turned_hour && it.by.is_some()) {
                    return;
                }
                if let Some(offer) = self.missions.offers.get_mut(index) {
                    offer.turned_hour = true;
                }
                let ahead = (hour - self.hour(seconds)).rem_euclid(24.0);
                let start = &mut self.config.start_time;
                *start = WorldTime::from_unix_seconds(start.unix_seconds + ahead * SECONDS_IN_HOUR);
            }
            Effect::Happen(happening) => {
                let by = self.missions.offers.get(index).map_or(0, |it| it.salt);
                let happened = &mut self.missions.happened;
                happened.retain(|(.., at_s)| seconds - at_s < SAME_AGAIN_S);
                let is_alike = |other: &Happening| discriminant(other) == discriminant(happening);
                if (happened.iter()).any(|(other, who, _)| *who != by && is_alike(other)) {
                    return;
                }
                happened.push((*happening, by, seconds));
                self.happens(*happening);
            }
            _ => {}
        }
    }

    /// Has something happen to the world.
    pub(in crate::play::server) fn happens(&mut self, happening: Happening) {
        let surprise = match happening {
            Happening::Quake(magnitude) => {
                self.quakes.ask(magnitude);
                return;
            }
            Happening::Surge(metres) => {
                self.surges.ask(metres);
                return;
            }
            Happening::Tsunami(metres) => {
                self.surges.ask_tsunami(metres, 0.0);
                return;
            }
            Happening::PowerCut(seconds) => {
                self.power.ask(seconds);
                return;
            }
            Happening::Landslide => {
                self.slides.ask();
                return;
            }
            Happening::WaterMain => {
                self.water_mains.ask(0.0);
                return;
            }
            Happening::GasLeak => {
                self.gas.ask(0.0);
                return;
            }
            Happening::Waterspout => {
                self.waterspouts
                    .ask(self.waterspouts.rules.begins_m * MADE_SPOUT_SHARE);
                return;
            }
            Happening::LostHiker => Surprise::LostHiker,
            Happening::Bees => Surprise::Bees,
            Happening::Landing => Surprise::Landing,
            Happening::Ditching => Surprise::Ditching,
            Happening::Sinkhole => Surprise::Sinkhole,
            Happening::WrongWay => Surprise::WrongWay,
        };
        self.surprises.want(surprise);
    }

    /// Has the weather be as a run wants it, or once no other before it wants something of it.
    pub(super) fn wish_sky(&mut self, index: usize, kind: Option<WeatherKind>) {
        let held = held_kind(&self.weather_model);
        let wishes = &mut self.missions.wishes;
        if wishes.is_empty() {
            self.missions.sky_before = Some(held);
        }
        match wishes.iter_mut().find(|(by, _)| *by == index) {
            Some((_, wish)) => *wish = kind,
            None => wishes.push((index, kind)),
        }
        if let Some((_, first)) = wishes.first() {
            self.weather_model.hold(*first);
        }
    }

    /// Has a run want nothing of the weather any more: it is as the next wants it, or as it was
    /// before.
    pub(super) fn let_sky_go(&mut self, index: usize) {
        let wishes = &mut self.missions.wishes;
        let before = wishes.len();
        wishes.retain(|(by, _)| *by != index);
        if wishes.len() == before {
            return;
        }
        match wishes.first() {
            Some((_, next)) => self.weather_model.hold(*next),
            None => {
                if let Some(before) = self.missions.sky_before.take() {
                    self.weather_model.hold(before);
                }
            }
        }
    }

    /// Takes back what a player was lent for a mission.
    pub(in crate::play::server) fn give_back_lent(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        for (item, count) in std::mem::take(&mut player.jobs.lent) {
            let gives = player.inventory.count(&item).min(count);
            let _ = player.inventory.remove(&item, gives);
        }
    }

    /// Tells all who were on a mission that a player made that it is over, and how it ended.
    pub(super) fn tell_made_over(
        &mut self,
        all: &[PeerId],
        index: usize,
        ending: Option<usize>,
        context: &mut ServerContext<'_>,
    ) {
        let Some(offer) = self.missions.offers.get(index) else {
            return;
        };
        if offer.giver.is_some() {
            return;
        }
        let endings = &offer.scenario.plot.endings;
        let ending = ending
            .and_then(|it| endings.get(it))
            .map(|it| it.id.clone());
        let on = (offer.by.and_then(|by| self.players.get(&by))).and_then(|it| it.jobs.on.as_ref());
        let since_s = on.map_or(0.0, |on| on.since_s);
        let seconds = (context.clock.simulated_seconds() - since_s) as f32;
        for peer in all {
            let told = self
                .players
                .get_mut(peer)
                .map(|it| it.jobs.told_made.take());
            if told.flatten().is_some() {
                let ending = ending.clone();
                tell(
                    *peer,
                    &ChallengeNews::MissionOver { ending, seconds },
                    context,
                );
            }
        }
    }

    /// Tells each player which mission that a player made they are on, where that is not what
    /// they were last told, and takes back what was lent for one that is over.
    pub(super) fn look_after_made(&mut self, context: &mut ServerContext<'_>) {
        for peer in self.players.keys().copied().collect::<Vec<_>>() {
            let is_on = self.is_on_made(peer);
            if !is_on {
                self.give_back_lent(peer);
            }
            let id = (self.players.get(&peer).filter(|_| is_on))
                .and_then(|player| self.on_mission(player))
                .map(|on| on.runner.scenario().id.clone());
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if player.jobs.told_made == id || self.playback.is_some() {
                continue;
            }
            player.jobs.told_made.clone_from(&id);
            let news = id.map_or(
                ChallengeNews::MissionOver {
                    ending: None,
                    seconds: 0.0,
                },
                ChallengeNews::MissionOn,
            );
            tell(peer, &news, context);
        }
    }

    /// Has the first player who is here begin the mission the session was started for, where
    /// nobody in it offers it.
    pub(in crate::play::server) fn begin_given(&mut self, context: &mut ServerContext<'_>) {
        if self.given_at_once.is_none() {
            return;
        }
        let first = self.players.iter().find(|(_, player)| player.world_known);
        let Some(peer) = first.map(|(peer, _)| *peer) else {
            return;
        };
        let Some(scenario) = self.given_at_once.take() else {
            return;
        };
        if let Err(problem) = self.begin_challenge(peer, scenario, None, context) {
            context
                .ports
                .telemetry
                .log(Severity::Warning, "play", &problem);
            say(peer, &problem, context);
        }
    }
}
