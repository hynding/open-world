//! Challenges that players begin themselves: ones they made, and ones that others share here.
//!
//! Whoever begins one is taken to its start and follows it in place of what the session is
//! about, until they leave it. Its vehicles are put out for them alone and are gone once they
//! are done with. What is shared here is a [`SharedChallenges`] in the server's world; each
//! player is told of it as it changes.

use super::stage::course_by;
use super::{PlayServer, Player};
use crate::{ChallengeAsks, Members, Moderators, ServerContext, SharedChallenges};
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_net::{Delivery, PeerId};
use ow_port_telemetry::Severity;
use ow_scenario::{Medal, Outcome, Runner, Scenario};
use ow_session::{ChallengeAsk, ChallengeNews, Chat, SharedChallenge};
use std::collections::BTreeMap;

/// How long a player waits between two asks that the server has work with, in seconds.
const ASK_EVERY_S: f64 = 1.0;
/// How far from where a player is a challenge may begin, in metres: the ground there has to
/// be in the world this server holds.
const BEGINS_WITHIN_M: f64 = 100_000.0;
/// How far apart players stand who begin at the same place, in metres.
const APART_M: f64 = 1.2;
/// How many places beside the start are tried for one that is free.
const PLACES_BESIDE: u32 = 12;
/// How often it is looked whether somebody has not been told what is shared, in ticks.
const TOLD_EVERY_TICKS: u64 = 15;

/// The challenge a player began themselves.
#[derive(Debug, Clone)]
pub(super) struct Chosen {
    /// The number it is shared under here, if it is.
    number: Option<u32>,
    /// What tells its course by the session's rules from any other.
    pub(super) course: u32,
    /// Where the player was before, to go back to if there is no ground at its start.
    from: Geodetic,
}

/// What is kept about challenges between ticks.
#[derive(Debug, Default)]
pub(super) struct Challenges {
    /// What each player was last told is shared.
    told: BTreeMap<PeerId, Vec<SharedChallenge>>,
    ticks: u64,
}

/// Why a player cannot be taken away from where they are, in words for them.
fn is_held(player: &Player) -> Option<&'static str> {
    if player.is_carried() || player.awaits_vehicle {
        return Some("Get off first");
    }
    if player.lifts.is_some() || player.holds.is_some() {
        return Some("Let go of what you hold first");
    }
    if player.composure.is_down() || !player.character.is_alive() {
        return Some("Get up first");
    }
    None
}

pub(super) fn tell(peer: PeerId, news: &ChallengeNews, context: &mut ServerContext<'_>) {
    send(peer, news.encode(), context);
}

fn send(peer: PeerId, bytes: Vec<u8>, context: &mut ServerContext<'_>) {
    let ports = &mut *context.ports;
    if let Err(error) = ports.net.send(peer, Delivery::ReliableOrdered, bytes) {
        ports.telemetry.log(
            Severity::Warning,
            "play",
            &format!("news of challenges not sent to peer {}: {error}", peer.0),
        );
    }
}

pub(super) fn say(peer: PeerId, words: &str, context: &mut ServerContext<'_>) {
    tell(peer, &ChallengeNews::Said(words.to_owned()), context);
}

/// The number of a player's device, and whether it is a moderator's.
pub(super) fn device_of(peer: PeerId, context: &ServerContext<'_>) -> (u64, bool) {
    let members = context.world.resource::<Members>();
    let token = members
        .and_then(|members| members.of(peer))
        .map_or(0, |member| member.token);
    let moderators = context.world.resource::<Moderators>();
    (token, moderators.is_some_and(|list| list.0.holds(token)))
}

/// The name a player goes by.
pub(super) fn name_of(peer: PeerId, context: &ServerContext<'_>) -> String {
    let members = context.world.resource::<Members>();
    members
        .and_then(|members| members.of(peer))
        .map(|member| member.name.clone())
        .unwrap_or_default()
}

impl PlayServer {
    /// Answers what players asked about challenges, and tells those who have not been told
    /// what is shared here.
    pub(super) fn step_challenges(&mut self, context: &mut ServerContext<'_>) {
        if let Some(playback) = &self.playback {
            for (peer, text) in playback.begins_now() {
                match text.map(|text| Scenario::parse(&text)) {
                    Some(Ok(scenario)) => {
                        let _ = self.begin_challenge(peer, scenario, None, context);
                    }
                    Some(Err(_)) => {}
                    None => self.leave_challenge(peer, context),
                }
            }
            return;
        }
        self.begin_given(context);
        let asks = context
            .world
            .resource_mut::<ChallengeAsks>()
            .map(|asks| std::mem::take(&mut asks.0))
            .unwrap_or_default();
        for (peer, ask) in asks {
            if self.players.contains_key(&peer) {
                self.take_ask(peer, ask, context);
            }
        }
        self.tell_what_is_shared(context);
    }

    /// Whether a player asks for something again too soon.
    fn is_hasty(&mut self, peer: PeerId, seconds: f64) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return true;
        };
        let is_hasty = seconds < player.asks_from_s;
        if !is_hasty {
            player.asks_from_s = seconds + ASK_EVERY_S;
        }
        is_hasty
    }

    fn take_ask(&mut self, peer: PeerId, ask: ChallengeAsk, context: &mut ServerContext<'_>) {
        if self.is_hasty(peer, context.clock.simulated_seconds()) {
            say(peer, "Not so fast: ask again in a moment", context);
            return;
        }
        let shared = |context: &ServerContext<'_>, number: u32| {
            let list = context.world.resource::<SharedChallenges>();
            list.and_then(|list| list.0.scenario(number)).cloned()
        };
        const GONE: &str = "That challenge is not shared here any more";
        match ask {
            ChallengeAsk::Begin(text) => {
                let own = self.practice_as_asked(&text);
                let begun = (own.map_or_else(|| Scenario::from_player(&text), Ok))
                    .and_then(|scenario| self.begin_challenge(peer, scenario, None, context));
                if let Err(problem) = begun {
                    say(peer, &problem, context);
                }
            }
            ChallengeAsk::BeginShared(number) => {
                let begun = shared(context, number)
                    .ok_or_else(|| GONE.to_owned())
                    .and_then(|scenario| {
                        self.begin_challenge(peer, scenario, Some(number), context)
                    });
                if let Err(problem) = begun {
                    say(peer, &problem, context);
                }
            }
            ChallengeAsk::Leave => self.leave_challenge(peer, context),
            ChallengeAsk::Share(text) => {
                let words = self
                    .share_challenge(peer, &text, context)
                    .unwrap_or_else(|problem| problem);
                say(peer, &words, context);
            }
            ChallengeAsk::TakeDown(number) => {
                let (token, moderates) = device_of(peer, context);
                let list = context.world.resource_mut::<SharedChallenges>();
                let taken =
                    list.map_or(Err(GONE), |list| list.0.take_down(number, token, moderates));
                match taken {
                    Ok(title) => {
                        let line = format!("a player took the shared challenge \"{title}\" down");
                        context.ports.telemetry.log(Severity::Info, "play", &line);
                        say(peer, &format!("{title} is not shared any more"), context);
                    }
                    Err(problem) => say(peer, problem, context),
                }
            }
            ChallengeAsk::Copy(number) => match shared(context, number) {
                Some(scenario) => tell(peer, &ChallengeNews::Copy(scenario.to_text()), context),
                None => say(peer, GONE, context),
            },
        }
    }

    /// Puts a player's challenge among those shared here. Returns what they are told of it.
    fn share_challenge(
        &mut self,
        peer: PeerId,
        text: &str,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let scenario = Scenario::from_player(text)?;
        let (token, _) = device_of(peer, context);
        let name = name_of(peer, context);
        let title = scenario.title.clone();
        if context.world.resource::<SharedChallenges>().is_none() {
            context.world.insert_resource(SharedChallenges::default());
        }
        let list = context.world.resource_mut::<SharedChallenges>();
        list.map_or(Err("Nothing can be shared here"), |list| {
            list.0.share(token, &name, scenario)
        })?;
        let line = format!("{name} shares the challenge \"{title}\"");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        Ok(format!("{title} is shared with everybody on this server"))
    }

    /// Tells each player across a network what is shared here where that is not what they
    /// were last told.
    fn tell_what_is_shared(&mut self, context: &mut ServerContext<'_>) {
        self.challenges.ticks += 1;
        if !self.challenges.ticks.is_multiple_of(TOLD_EVERY_TICKS)
            || !context.ports.net.capabilities().remote
        {
            return;
        }
        let players = &self.players;
        self.challenges
            .told
            .retain(|peer, _| players.contains_key(peer));
        for peer in self.players.keys().copied().collect::<Vec<_>>() {
            let (token, moderates) = device_of(peer, context);
            let board = context
                .world
                .resource::<SharedChallenges>()
                .map(|list| list.0.board(token, moderates))
                .unwrap_or_default();
            // Nobody is told that there is nothing.
            let told = self.challenges.told.entry(peer).or_default();
            if *told != board {
                told.clone_from(&board);
                tell(peer, &ChallengeNews::Board(board), context);
            }
        }
    }

    /// Takes a player to the start of a challenge and has them follow it. Fails, with words
    /// for them, where they or the challenge cannot.
    pub(super) fn begin_challenge(
        &mut self,
        peer: PeerId,
        mut scenario: Scenario,
        number: Option<u32>,
        context: &mut ServerContext<'_>,
    ) -> Result<(), String> {
        let start = scenario
            .start
            .ok_or("The challenge does not say where it begins")?;
        let place = Geodetic::from_degrees(start.latitude_deg, start.longitude_deg, 0.0);
        let player = self.players.get(&peer).ok_or("You are not here yet")?;
        if let Some(problem) = is_held(player) {
            return Err(problem.to_owned());
        }
        let is_here = self
            .config
            .area
            .is_none_or(|area| area.contains(place.latitude_rad, place.longitude_rad))
            && place.to_ecef().distance(player.place.to_ecef()) < BEGINS_WITHIN_M;
        if !is_here {
            return Err("The challenge begins too far from here".to_owned());
        }
        if scenario.is_mission() {
            let past = player.jobs.past();
            if number.is_some() && !scenario.may_follow(past) {
                return Err("Another mission comes before this one".to_owned());
            }
            // What is played again from a recording has all it asks about with it.
            scenario.suppose_what_it_follows(past);
            scenario.suppose_all_of(past);
        }
        let place = self.free_beside(peer, place, start.heading_deg.to_radians());
        let heading_rad = start.heading_deg.to_radians();
        let was_at = self.ends_practice(peer).map(|(place, _)| place);
        self.leave_made(peer, context);
        if scenario.is_mission() {
            self.leave_challenge(peer, context);
            // What is left out of it where it is recorded was not there.
            if self.playback.is_none()
                && let Some(words) = self.fit_made(peer, &mut scenario, context)
            {
                say(peer, words, context);
            }
        }
        self.drop_mission(peer, context);
        self.let_go_of(peer, context);
        self.leave_props(peer);
        self.stage.add_props(peer, &scenario.props);
        self.note_begun(peer, Some(&scenario), context);
        let title = scenario.title.clone();
        let course = course_by(&scenario, &self.config);
        let Some(player) = self.players.get_mut(&peer) else {
            return Ok(());
        };
        player.aloft_m = start.aloft_m;
        player.deck_m = start.deck_m;
        if scenario.is_mission() {
            let from = player.place;
            self.put_at(peer, place, heading_rad);
            self.begin_made(peer, scenario, from, (place, heading_rad), context);
            let line = format!("a player begins the mission \"{title}\"");
            context.ports.telemetry.log(Severity::Info, "play", &line);
            return Ok(());
        }
        let from = match &player.chosen {
            Some(chosen) if !player.world_known => chosen.from,
            _ => player.place,
        };
        let from = was_at.unwrap_or(from);
        player.chosen = Some(Chosen {
            number,
            course,
            from,
        });
        player.follow(scenario.clone());
        self.begins_practice(peer, &scenario, (from, (place, heading_rad)));
        self.put_at(peer, place, heading_rad);
        let line = format!("a player begins \"{title}\"");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        Ok(())
    }

    /// Has a player follow what the session is about again, where they are. Whoever waits
    /// for ground that does not come is put back where they were.
    fn leave_challenge(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        if self.leave_made(peer, context) {
            self.note_begun(peer, None, context);
            return;
        }
        let back = self.ends_practice(peer);
        let scenario = self.config.scenario.clone();
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(chosen) = player.chosen.take() else {
            return;
        };
        let title = player.runner.scenario().title.clone();
        player.follow(scenario);
        player.aloft_m = None;
        if let Some((place, heading_rad)) = back {
            player.deck_m = Some(place.height_m);
            self.let_go_of(peer, context);
            self.put_at(peer, place, heading_rad);
        } else if !player.world_known {
            player.deck_m = Some(chosen.from.height_m);
            let heading_rad = player.character.facing_rad;
            self.put_at(peer, chosen.from, heading_rad);
        }
        self.leave_props(peer);
        self.note_begun(peer, None, context);
        let line = format!("a player left \"{title}\"");
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }

    /// Notes in the recording being made that a player began a challenge, or left theirs.
    fn note_begun(
        &self,
        peer: PeerId,
        scenario: Option<&Scenario>,
        context: &mut ServerContext<'_>,
    ) {
        if self.config.record
            && let Some(recording) = context
                .world
                .resource_mut::<crate::play::replay::Recording>()
        {
            let tick = recording.ticks.len() as u64;
            let text = scenario.map(Scenario::to_text);
            recording.begins.push((tick, peer, text));
        }
    }

    /// The place itself, or one beside it where other players stand there already.
    fn free_beside(&self, peer: PeerId, place: Geodetic, heading_rad: f64) -> Geodetic {
        let frame = LocalFrame::at(place);
        let ahead = ow_character::heading_vector(heading_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let others: Vec<DVec3> = self
            .players
            .iter()
            .filter(|(other, _)| **other != peer)
            .map(|(_, player)| {
                let at = frame.to_local(player.place.to_ecef());
                DVec3::new(at.x, 0.0, at.z)
            })
            .collect();
        // To the right and to the left in turn, ever farther out.
        let beside = (0..PLACES_BESIDE).map(|number| {
            let out_m = f64::from(number.div_ceil(2)) * APART_M;
            right * if number % 2 == 0 { -out_m } else { out_m }
        });
        let free = |at: &DVec3| {
            others
                .iter()
                .all(|other| other.distance(*at) >= APART_M * 0.9)
        };
        let at = beside.into_iter().find(free).unwrap_or(DVec3::ZERO);
        let mut place = Geodetic::from_ecef(frame.to_world(at));
        place.height_m = 0.0;
        place
    }

    /// Has a player let go of whatever takes them along: a vehicle, a wave or a canopy.
    pub(super) fn let_go_of(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        self.leave_court(peer, context);
        self.leave_sport(peer, context);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.surf = None;
        player.air = None;
        player.along = None;
        player.fetched = None;
        let (driving, riding) = (player.driving.take(), player.riding.take());
        if let Some(unit) = driving.and_then(|index| self.cars.get_mut(index)) {
            unit.driver = None;
        }
        if let Some(index) = riding {
            self.release_craft(index);
        }
    }

    /// Puts a player who is in nothing somewhere else, as they are, to stand there once the
    /// ground is here.
    pub(super) fn put_at(&mut self, peer: PeerId, place: Geodetic, heading_rad: f64) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let mut fresh = Character::new(DVec3::ZERO, heading_rad, &self.character_rules);
        fresh.health = player.character.health;
        fresh.mode = Mode::OnFoot;
        player.character = fresh;
        player.place = place;
        player.air = None;
        player.fetched = None;
        player.deck_waited = 0;
        player.world_known = false;
    }

    /// Notes the time in which a player finished a challenge that is shared here, and tells
    /// everybody of the best.
    pub(super) fn challenge_finished(
        &mut self,
        peer: PeerId,
        outcome: Outcome,
        context: &mut ServerContext<'_>,
    ) {
        let chosen = self
            .players
            .get(&peer)
            .and_then(|player| Some((player.chosen.as_ref()?, player.runner.scenario())));
        let Some((chosen, scenario)) = chosen else {
            return;
        };
        let (Some(number), course, title) = (chosen.number, chosen.course, scenario.title.clone())
        else {
            return;
        };
        let name = name_of(peer, context);
        let seconds = outcome.seconds as f32;
        let is_best = context
            .world
            .resource_mut::<SharedChallenges>()
            .is_some_and(|list| list.0.finished(number, course, seconds, &name));
        if !is_best {
            return;
        }
        let time = ow_scenario::minutes(outcome.seconds);
        let medal = outcome.medal.map_or("", Medal::word);
        let line = format!("{name} has the best time on \"{title}\": {time} {medal}");
        let line = line.trim_end();
        context.ports.telemetry.log(Severity::Info, "play", line);
        let said = Chat {
            from: String::new(),
            text: format!("{name} has the best time on {title}: {time}"),
            to_group: false,
        };
        let bytes = said.encode();
        for peer in self.players.keys() {
            send(*peer, bytes.clone(), context);
        }
    }
}

impl Player {
    /// Has the player follow another scenario from its first step.
    fn follow(&mut self, scenario: Scenario) {
        self.script_step = (!scenario.steps.is_empty()).then_some(0);
        self.script_done = false;
        self.kept.clear();
        self.news.clear();
        self.said = None;
        self.runner = Runner::new(scenario);
    }
}
