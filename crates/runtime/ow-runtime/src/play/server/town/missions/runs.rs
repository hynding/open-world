//! Several groups on the same mission at the same time.
//!
//! A mission that somebody offers stands there for everybody, and is never used up. Whoever
//! takes it on begins a going through it of their own, a run, with its own people, things,
//! objects and vehicles, and its own ending; the next to come by is offered the mission as the
//! first was. Whoever offered it goes along into the run, and is there again for the others.
//! What of all that each player sees is the business of [`super::seen`].
//!
//! A run has a number that goes with everybody who is on it into what is kept of them and over
//! to other servers. Friends who come back with the same number are on it together again,
//! whoever of them is there first.

use super::{
    AT_HOME_M, Does, Missions, Offer, OnMission, Pose, Role, Spot, TOLD_FOR_S, apart, kept_place,
    kept_role,
};
use crate::ServerContext;
use crate::play::Digest;
use crate::play::server::town::Panel;
use crate::play::server::{PlayServer, Player};
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_scenario::{Checkpoint, Runner};
use ow_session::{KeptDone, KeptMission, KeptMissions, KeptPose};
use std::collections::VecDeque;

impl Missions {
    /// Whether that is a mission as it is offered, and not somebody's going through one.
    pub(super) fn is_standing(&self, index: usize) -> bool {
        index < self.standing
    }

    /// The missions that are offered.
    pub(super) fn standing(&self) -> impl Iterator<Item = (usize, &Offer)> {
        self.offers.iter().enumerate().take(self.standing)
    }

    /// The runs of an offered mission that are on now.
    pub(super) fn runs_of(&self, standing: usize) -> impl Iterator<Item = (usize, &Offer)> {
        let runs = self.offers.iter().enumerate().skip(self.standing);
        runs.filter(move |(_, run)| run.of == Some(standing) && run.by.is_some())
    }

    /// Whether another group can take an offered mission on.
    pub(super) fn has_room(&self, standing: usize) -> bool {
        (self.runs_of(standing).count() as f64) < self.rules.groups_most.max(1.0)
    }

    /// Puts a run in, where one of its kind is over if there is such a place.
    pub(super) fn put_in(&mut self, run: Offer) -> usize {
        let runs = self.offers.iter().enumerate().skip(self.standing);
        let free = runs
            .filter(|(_, it)| it.by.is_none() && it.giver.is_some() == run.giver.is_some())
            .map(|(index, _)| index)
            .next();
        let index = free.unwrap_or(self.offers.len());
        match self.offers.get_mut(index) {
            Some(slot) => *slot = run,
            None => self.offers.push(run),
        }
        index
    }
}

impl PlayServer {
    /// A number for a run that somebody begins now: no other has it, on this server or the
    /// next.
    pub(super) fn run_number(&self, peer: PeerId, context: &ServerContext<'_>) -> u64 {
        let seconds = context.clock.simulated_seconds();
        let mut digest = Digest::new();
        digest.u64(peer.0);
        digest.u64(context.clock.tick().0);
        digest.u64(self.world_time(seconds).unix_seconds.to_bits());
        if let Some(player) = self.players.get(&peer) {
            digest.u64(player.place.latitude_rad.to_bits());
            digest.u64(player.place.longitude_rad.to_bits());
        }
        digest.value().max(1)
    }

    /// The friend near a player who leads a run of an offered mission, if one does.
    pub(super) fn friend_near_on(&self, peer: PeerId, standing: usize) -> Option<PeerId> {
        let within_m = self.missions.rules.joins_within_m;
        let here = self.players.get(&peer)?.place;
        let mut runs = self.missions.runs_of(standing).filter_map(|(_, it)| it.by);
        runs.find(|lead| {
            let lead_at = self.players.get(lead).map(|it| it.place);
            self.friends.are(peer, *lead) && lead_at.is_some_and(|at| apart(here, at).0 <= within_m)
        })
    }

    /// The friend of a player who leads a run of an offered mission, wherever they are.
    pub(super) fn friend_on(&self, player: &Player, standing: usize) -> Option<PeerId> {
        let mut runs = self.missions.runs_of(standing).filter_map(|(_, it)| it.by);
        runs.find(|lead| self.leads_a_friend(*lead, player))
    }

    /// A player takes on the mission they were asked about: they begin a run of it.
    pub(super) fn begin_mission(
        &mut self,
        peer: PeerId,
        standing: usize,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        // Two who stand there together and both say yes are on it together.
        if let Some(friend) = self.friend_near_on(peer, standing) {
            if let Some(player) = self.players.get_mut(&peer) {
                player.jobs.on = None;
            }
            self.join_mission(peer, friend, seconds);
            return;
        }
        let number = self.run_number(peer, context);
        let has_room = self.missions.has_room(standing);
        let (Some(offer), Some(player)) = (
            self.missions.offers.get_mut(standing),
            self.players.get_mut(&peer),
        ) else {
            return;
        };
        if !has_room {
            player.jobs.on = None;
            let words = format!("{}: somebody else is on it", offer.scenario.title);
            player.said = Some((words, seconds + TOLD_FOR_S));
            return;
        }
        let mut run = Offer::of(offer.scenario.clone(), offer.giver, number);
        (run.of, run.number, run.by) = (Some(standing), number, Some(peer));
        run.cast = run.at_first(true);
        // Whoever offered it goes along as they stand, if they do.
        let by_phone = offer.scenario.is_offered_by_phone();
        let giver = offer.giver.filter(|_| !by_phone);
        if let Some(giver) = giver
            && let (Some(role), Some(stood)) = (run.cast.get_mut(giver), offer.cast.get(giver))
        {
            if let Some(person) = self.town.somebody(stood.id) {
                person.id = role.id;
            }
            *role = Role {
                id: role.id,
                ..stood.clone()
            };
        }
        offer.cast = offer.at_first(false);
        let cast = run.cast.clone();
        let props = run.scenario.props.clone();
        let line = format!("a player takes on the mission \"{}\"", run.scenario.title);
        context.ports.telemetry.log(Severity::Info, "play", &line);
        player.jobs.ending = None;
        player.jobs.seeks = None;
        player.jobs.side = 0;
        player.jobs.calls.forget_ring();
        let index = self.missions.put_in(run);
        if let Some(on) = &mut player.jobs.on {
            on.index = index;
            on.begun = true;
            on.sky = None;
            on.since_s = seconds;
            on.cast = cast;
            on.from = (player.place, player.character.facing_rad);
        }
        self.stage.add_props(peer, &props);
    }

    /// Whatever a player was on is over: its people go about their day, and what it put out
    /// goes.
    pub(in crate::play::server) fn free_mission(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) {
        self.parts_from_lead(peer);
        if let Some(player) = self.players.get_mut(&peer) {
            player.jobs.on = None;
            if player.panel == Panel::Job {
                player.panel = Panel::Closed;
            }
        }
        for index in self.missions.standing..self.missions.offers.len() {
            let offer = self.missions.offers.get(index);
            if offer.is_some_and(|offer| offer.by == Some(peer)) {
                self.end_run(index, context);
                self.leave_props(peer);
            }
        }
    }

    /// Is done with a run.
    fn end_run(&mut self, index: usize, context: &mut ServerContext<'_>) {
        // Whoever kept out of it may be in on the next that has its place.
        for player in self.players.values_mut() {
            player.jobs.stays_out = player.jobs.stays_out.filter(|it| *it != index);
        }
        let Some(offer) = self.missions.offers.get_mut(index) else {
            return;
        };
        offer.by = None;
        let of = offer.of;
        let fresh = offer.at_first(false);
        let cast = std::mem::replace(&mut offer.cast, fresh);
        if of.is_some() {
            offer.cast.clear();
        }
        let (giver, watch) = (offer.giver, offer.watch.clone());
        for (member, role) in cast.iter().enumerate() {
            let stands = of.filter(|_| Some(member) == giver && role.spot.is_some());
            if stands.is_some_and(|of| self.stands_again(role, of, member, context)) {
                continue;
            }
            if let Some(person) = self.town.somebody(role.id) {
                person.is_let_go();
            }
        }
        if let Some(standing) = of.and_then(|of| self.missions.offers.get_mut(of)) {
            standing.watch.ended = watch.ended;
            standing.watch.failures = watch.failures;
        }
        self.let_sky_go(index);
        self.clear_things(index, context);
        self.clear_objects(index, context);
    }

    /// Has whoever offered a mission do so again after a run, if they stand where they did
    /// then. Returns whether they do.
    fn stands_again(
        &mut self,
        was: &Role,
        standing: usize,
        giver: usize,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(offer) = self.missions.offers.get(standing) else {
            return false;
        };
        let home = offer
            .home(giver)
            .filter(|_| !offer.scenario.is_offered_by_phone());
        let (Some(home), Some(id)) = (home, offer.cast.get(giver).map(|it| it.id)) else {
            return false;
        };
        let person = self.town.somebody(was.id);
        let Some(here) = person
            .map(|it| it.place)
            .filter(|at| apart(home.at, *at).0 < AT_HOME_M)
        else {
            return false;
        };
        // They have been there for the others meanwhile.
        if self.town.somebody(id).is_some() {
            (self.town).take_away(was.id, context.world, context.ports.physics.as_mut());
            return true;
        }
        let Some(person) = self.town.somebody(was.id) else {
            return false;
        };
        person.id = id;
        person.plays_a_part(None);
        let heading_rad = person.heading_rad;
        let offer = self.missions.offers.get_mut(standing);
        if let Some(role) = offer.and_then(|offer| offer.cast.get_mut(giver)) {
            role.spot = Some(Spot {
                at: here,
                heading_rad,
                deck_m: Some(here.height_m),
            });
        }
        true
    }

    /// Has friends who each have the same run be on it together again: they came back after
    /// the server did, or over from another. The one who has gone on with it here the longest
    /// leads, and it stands as it does with them.
    pub(super) fn gather_runs(&mut self, context: &mut ServerContext<'_>) {
        let runs = self.missions.offers.iter().enumerate();
        let runs: Vec<(u64, f64, PeerId, usize)> = runs
            .filter(|(_, run)| run.number != 0)
            .filter_map(|(index, run)| {
                let lead = run.by?;
                let on = self.players.get(&lead)?.jobs.begun()?;
                Some((run.number, on.since_s, lead, index))
            })
            .collect();
        for (number, since_s, lead, index) in &runs {
            let stays = runs.iter().find(|(other, began_s, by, _)| {
                other == number
                    && (*began_s, *by) < (*since_s, *lead)
                    && self.friends.are(*lead, *by)
            });
            if let Some((_, _, host, _)) = stays {
                self.goes_over_to(*lead, *index, *host, context);
            }
        }
    }

    /// Has somebody, and those who are on a run with them, be on that of a friend instead,
    /// which is the same.
    fn goes_over_to(
        &mut self,
        lead: PeerId,
        index: usize,
        host: PeerId,
        context: &mut ServerContext<'_>,
    ) {
        let all = self.on_together(lead);
        self.clear_cast(index, context);
        self.free_mission(lead, context);
        let seconds = context.clock.simulated_seconds();
        for peer in all {
            if self.friends.are(peer, host) {
                self.parts_from_lead(peer);
                self.join_mission(peer, host, seconds);
            }
        }
        let line = "a player is on a mission with a friend again";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// Puts a player back on the mission they were on where they were before.
    pub(in crate::play::server) fn go_on_with(
        &mut self,
        peer: PeerId,
        kept: KeptMission,
        context: &mut ServerContext<'_>,
    ) {
        let fresh = self.run_number(peer, context);
        let found = self.missions.standing().find(|(_, it)| {
            it.scenario.id == kept.id
                && it.course == kept.course
                && it.cast.len() == kept.cast.len()
        });
        let (Some((standing, offer)), Some(player)) = (found, self.players.get_mut(&peer)) else {
            let line = format!("the mission {:?} cannot be gone on with here", kept.id);
            context.ports.telemetry.log(Severity::Info, "play", &line);
            return;
        };
        let number = if kept.run == 0 { fresh } else { kept.run };
        // The people of the same run that a friend has here are others until the two are one.
        let is_there = self.missions.offers.iter().any(|it| it.salt == number);
        let salt = if is_there { fresh } else { number };
        let mut run = Offer::of(offer.scenario.clone(), offer.giver, salt);
        (run.of, run.number, run.by) = (Some(standing), number, Some(peer));
        run.cast = run.at_first(true);
        for (role, kept) in run.cast.iter_mut().zip(kept.cast) {
            role.spot = kept.place.map(|place| Spot {
                at: Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0),
                heading_rad: place.heading_rad,
                deck_m: Some(place.height_m),
            });
            let way: VecDeque<(f64, f64)> = (kept.way.iter())
                .map(|(north, east)| (north.to_degrees(), east.to_degrees()))
                .collect();
            role.pose = match kept.pose {
                KeptPose::Stands => Pose::Stands,
                KeptPose::Dances => Pose::Dances,
            };
            role.does = match (kept.follows, way.is_empty()) {
                (true, _) => Does::Follows,
                (false, true) => Does::Stands,
                (false, false) => Does::Goes(way),
            };
        }
        let mut runner = Runner::new(run.scenario.clone());
        runner.remember(player.jobs.past.clone());
        runner.go_on_from(Checkpoint::from_kept(
            kept.step as usize,
            kept.marks,
            kept.taken.into_iter().map(|it| it as usize).collect(),
        ));
        let place = kept.place;
        let from = Geodetic::new(place.latitude_rad, place.longitude_rad, place.height_m);
        for (member, role) in run.cast.iter_mut().enumerate() {
            if let Some(object) = runner.raids(member) {
                role.does = Does::Raids(object);
            }
            if let Some(whom) = runner.menaces(member) {
                role.does = Does::Menaces(whom);
            }
        }
        let (cast, props) = (run.cast.clone(), run.scenario.props.clone());
        player.jobs.on = Some(OnMission {
            index: self.missions.put_in(run),
            runner,
            begun: true,
            news: Vec::new(),
            from: (from, place.heading_rad),
            cast,
            sky: None,
            came_from: None,
            since_s: context.clock.simulated_seconds(),
            all: Vec::new(),
        });
        self.stage.add_props(peer, &props);
    }

    /// What is kept of a player's missions: the one they are on as it was at
    /// its last checkpoint, or as it is now if they go on with it at once. Whoever is on one
    /// with a friend keeps it as the friend does.
    pub(in crate::play::server) fn kept_missions(
        &self,
        player: &Player,
        at_once: bool,
    ) -> KeptMissions {
        let done = player.jobs.past.all().map(|(id, went)| KeptDone {
            id: id.to_owned(),
            ending: went.ending.clone(),
            notes: went.notes.iter().cloned().collect(),
        });
        let done = done.collect();
        let on = self.on_mission(player).and_then(|on| {
            let offer = self.missions.offers.get(on.index)?;
            // One that a player made is known here by nothing but them.
            offer.giver?;
            let now = on.runner.now();
            let (at, cast, (place, heading_rad)) = if at_once {
                let here = (player.place, player.character.facing_rad);
                (&now, &offer.cast, here)
            } else {
                let from = player.jobs.with.map_or(on.from, |with| with.from);
                (on.runner.checkpoint(), &on.cast, from)
            };
            Some(KeptMission {
                id: offer.scenario.id.clone(),
                course: offer.course,
                run: offer.number,
                step: at.step as u32,
                marks: at.kept_words(),
                taken: at.taken.iter().map(|it| *it as u32).collect(),
                place: kept_place(place, heading_rad),
                cast: cast.iter().map(kept_role).collect(),
            })
        });
        KeptMissions { done, on }
    }
}
