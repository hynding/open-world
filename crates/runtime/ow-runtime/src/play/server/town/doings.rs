//! What people do on the street besides walking along it, looked over twice a second: who
//! goes into a shop, who comes home or sets out, who has met somebody, and who keeps away
//! from a player or says hello to one.

use super::buskers::Music;
use super::homes::Home;
use super::parties::Party;
use super::{Person, Town, apart};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_agents::{Composure, Deed, Seen, Stance, Topic, activity_at, say};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::ServerArea;
use ow_sound::NoiseKind;

/// How near the end of a house's path somebody is who goes in, in metres.
const GATE_WITHIN_M: f64 = 4.5;
/// How far off the end of a path may be for that to be measured over the ground, in metres.
const LOOKED_AT_WITHIN_M: f64 = 20.0;
/// Nobody comes out of a house whose door is this near a player, in metres.
const DOOR_CLEAR_M: f64 = 4.0;
/// How far above or below a player somebody may be and still have to do with them, in metres.
const LEVEL_WITHIN_M: f64 = 2.5;
/// How long what somebody calls out is shown, in seconds.
const CALLS_FOR_S: f64 = 4.0;
/// How far off they are before they call out to the same player again, in metres.
const CALLS_AGAIN_BEYOND_M: f64 = 60.0;
/// Mixed into the count of looks for who comes out of a house.
const OUT_SALT: u64 = 0x646f_6f72;
/// The hour from which whoever is on the way between home and work goes home.
const HOMEWARD_FROM_HOUR: f64 = 13.0;

/// What the log says when somebody first does each of these things.
pub(super) const SHOPS: &str = "somebody goes into a shop";
pub(super) const HIDES: &str = "somebody runs into a shop to hide";
pub(super) const TALK: &str = "two people stop to talk";
const SETS_OUT: &str = "somebody comes out of their house";
const COMES_HOME: &str = "somebody comes home";

/// What people do in their days, for checks and tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DailyWatch {
    /// How many are in a shop now, or on their way in or out.
    pub shoppers: usize,
    /// How many of them stand inside.
    pub inside: usize,
    /// How many times somebody has gone to a shop.
    pub went_in: u32,
    /// How many have come out with something in their hand.
    pub bought: u32,
    /// How many times somebody has run into one to hide.
    pub hid: u32,
    /// How many hide now.
    pub hiding: usize,
    /// How many have come out of their houses.
    pub set_out: u32,
    /// How many have come home.
    pub came_home: u32,
    /// How many talk with each other now.
    pub chatting: usize,
    /// How many times two have stopped to talk.
    pub chats: u32,
    /// How many walk with somebody now.
    pub together: usize,
    /// How many times somebody has seen a player do harm to another.
    pub saw: u32,
    /// How many times somebody was told of it.
    pub told: u32,
    /// How many times somebody has turned round for a player they are wary of.
    pub turned_back: u32,
    /// How many times somebody has called out to a player they know.
    pub hailed: u32,
}

/// What somebody has on their mind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct News {
    pub(super) what: Seen,
    /// Whether they were told and did not see it themselves.
    pub(super) is_told: bool,
    /// How much longer they speak of it, in seconds.
    pub(super) left_s: f64,
}

impl Person {
    /// Whether they walk along and may turn to something else. A guide keeps to the tour.
    pub(super) fn is_free(&self) -> bool {
        self.is_walking() && !self.leads_tour()
    }

    /// Whether they walk along and do nothing else.
    pub(super) fn is_walking(&self) -> bool {
        self.composure == Composure::Calm
            && self.hired.is_none()
            && !self.runs
            && self.crossing.is_none()
            && self.at_stop.is_none()
            && self.rest.is_none()
            && self.music.is_none()
    }

    /// Has something they saw or were told on their mind for `for_s` seconds. What they saw
    /// themselves counts for more.
    pub(super) fn hears_of(&mut self, what: Seen, is_told: bool, for_s: f64) {
        if is_told && self.news.is_some_and(|news| !news.is_told) {
            return;
        }
        self.news = Some(News {
            what,
            is_told,
            left_s: for_s,
        });
    }
}

impl Town {
    /// Has some of those who walk by the houses near them go in, and somebody else come out
    /// of one now and then. `dt` is how long ago that was last seen to, in seconds.
    pub(super) fn look_for_homes(
        &mut self,
        (dt, hour): (f64, f64),
        outdoor_share: impl Fn(DVec3) -> f64,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let rules = self.daily;
        let has_orders = self.rounds.enabled >= 0.5;
        if rules.homes >= 0.5 || has_orders {
            self.know_doors(ground);
        }
        if rules.homes < 0.5 {
            return;
        }
        let nearest_m = |at: DVec3| {
            let away = players.iter().map(|eye| eye.distance(at));
            away.fold(f64::MAX, f64::min)
        };
        let mut near: Vec<(Home, DVec3, u64)> = Vec::new();
        for house in self.doors.values().flatten() {
            if nearest_m(house.gate) < rules.homes_within_m {
                near.push((house.home, house.gate, house.number));
            }
        }
        let mut come_home: Vec<(u64, Home)> = Vec::new();
        for person in &mut self.people {
            if !person.is_free() || person.home.is_some() {
                continue;
            }
            let at = person.place.to_ecef();
            let theirs = near.iter().find(|(home, gate, number)| {
                gate.distance(at) < LOOKED_AT_WITHIN_M
                    && apart(person.place, home.gate()).0 < GATE_WITHIN_M
                    && (person.ways.leads_to(*number)
                        || person.ways.bound.is_none()
                            && rules.comes_home(person.id, *number, hour))
                    && !super::buskers::is_on_road(&self.stretches, home.gate())
            });
            if let Some((home, ..)) = theirs {
                person.home = Some(home.in_the_street());
                person.music = Some(Music::Leaves);
                self.daily_watch.came_home += 1;
                self.begun.push((COMES_HOME, home.gate()));
                if person.party.is_some() {
                    come_home.push((person.id, *home));
                }
            }
        }
        self.come_home_with(&come_home);
        self.looks += 1;
        let mut rng = SeededRng::new(self.looks ^ OUT_SALT);
        if near.is_empty() {
            return;
        }
        let lot = rng.next_f64();
        let Some((home, gate, _)) = near.get(rng.index(near.len())).copied() else {
            return;
        };
        if lot >= rules.sets_out(dt, hour, outdoor_share(gate)) {
            return;
        }
        let door = home.door().to_ecef();
        let id = rng.next_u64();
        if nearest_m(door) < DOOR_CLEAR_M
            || PlayServer::is_ceded(ceded, door)
            || self.people.iter().any(|person| person.id == id)
        {
            return;
        }
        let at = home.door();
        if ground
            .surface_m(at.latitude_rad, at.longitude_rad, at.height_m)
            .is_none()
        {
            return;
        }
        let to = LocalFrame::at(home.door()).to_local(home.gate().to_ecef());
        let mut person = self.someone_at(id, home.door(), to.x.atan2(-to.z), world);
        person.stand_on(ground);
        person.show(world);
        person.home = Some(home);
        person.music = Some(Music::SetsOut);
        self.people.push(person);
        if let Some(group) = self.groups.out_with(&rules, id) {
            self.bring_company(id, Party::out_of(group, home.door()), world);
        }
        self.daily_watch.set_out += 1;
        self.begun.push((SETS_OUT, home.gate()));
    }

    /// Has somebody think of what they were given.
    pub(in crate::play::server) fn is_given(&mut self, who: u64) {
        let for_s = self.daily.speaks_of_it_s;
        if let Some(person) = self.people.iter_mut().find(|person| person.id == who) {
            person.hears_of(Seen::Gift, false, for_s);
        }
    }

    /// Counts for checks and tools what people do now.
    fn note_doings(&mut self) {
        let watch = &mut self.daily_watch;
        let visits = || self.people.iter().filter_map(Person::visit);
        watch.shoppers = visits().filter(|visit| !visit.hides).count();
        watch.inside = visits().filter(|visit| visit.is_there()).count();
        watch.hiding = visits().filter(|visit| visit.hides).count();
        let chats = self.people.iter().filter_map(Person::chats_with);
        watch.chatting = chats.count();
        watch.together = 2 * self.people.iter().filter_map(Person::beside).count();
    }
}

impl PlayServer {
    /// Has the people on the streets turn to what there is to do, `dt` seconds after they last
    /// did.
    pub(super) fn look_for_doings(
        &mut self,
        (dt, hour): (f64, f64),
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let busy = self.talked_to();
        let skies = self.skies();
        let outdoor_share = |at: DVec3| skies.at(at).outdoor_share();
        self.town.look_for_homes(
            (dt, hour),
            outdoor_share,
            players,
            &self.ceded,
            &self.ground,
            context.world,
        );
        let known: Vec<(String, Geodetic)> = (self.config.cab_stops.iter())
            .map(|stop| (stop.name.clone(), stop.place))
            .collect();
        self.town.send_people(hour, &known);
        self.town.feel();
        let now_s = context.clock.simulated_seconds();
        (self.town).mind_hail(|at| skies.at(at).hail(now_s), now_s);
        self.town.look_for_shoppers(hour, &self.ground);
        self.town.look_for_chats(&busy, &self.ground);
        if let Some(at) = (self.town).look_for_quarrels(dt, &busy, players, &self.ground) {
            let (latitude_deg, longitude_deg) = (at.latitude_deg(), at.longitude_deg());
            let line = format!("two people quarrel at {latitude_deg:.6}, {longitude_deg:.6}");
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        self.town
            .look_after_parties(&busy, &self.ground, context.world);
        self.town.find_room_beside(&self.ground);
        self.meet_players(&busy, context.clock.simulated_seconds());
        self.hear_guides(context.clock.simulated_seconds(), context);
        self.town.note_doings();
        for (what, at) in std::mem::take(&mut self.town.begun) {
            // Once for each is enough to say that they do.
            if self.town.told_of.contains(&what) {
                continue;
            }
            self.town.told_of.push(what);
            let line = format!(
                "{what}, at {:.5}, {:.5}",
                at.latitude_deg(),
                at.longitude_deg()
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        context.world.insert_resource(self.town.daily_watch);
    }

    /// Whom players talk to.
    pub(super) fn talked_to(&self) -> Vec<u64> {
        let panels = self.players.values().map(|player| &player.panel);
        panels
            .filter_map(|panel| match panel {
                super::Panel::Talk { person, .. }
                | super::Panel::Ask {
                    whom: super::Whom::Street(person),
                    ..
                } => Some(*person),
                _ => None,
            })
            .collect()
    }

    /// Has those who are wary of a player turn round before they come to them and tell them
    /// so, and friends say hello.
    fn meet_players(&mut self, busy: &[u64], seconds: f64) {
        let rules = self.town.daily;
        for (peer, player) in &mut self.players {
            if player.driving.is_some() || player.air.is_some() || player.composure.is_down() {
                continue;
            }
            for person in &mut self.town.people {
                let (away_m, up_m) = apart(person.place, player.place);
                if person.hailed == Some(*peer) && away_m > CALLS_AGAIN_BEYOND_M {
                    person.hailed = None;
                }
                let within_m = rules.turns_back_within_m.max(rules.hails_within_m);
                if away_m > within_m || up_m.abs() > LEVEL_WITHIN_M || busy.contains(&person.id) {
                    continue;
                }
                let stance = player.regard.stance(person.id, &self.town.regard);
                let recall = player.regard.recall(person.id);
                let is_free = person.is_free();
                let topic = match stance {
                    Stance::Stranger => match recall {
                        // Whoever has talked with them often enough says hello first.
                        Some(recall)
                            if is_free
                                && f64::from(recall.times) >= self.town.living.says_hello_from
                                && away_m < rules.hails_within_m =>
                        {
                            Topic::GreetingAgain(recall)
                        }
                        _ => continue,
                    },
                    Stance::Wary => {
                        if is_free && is_ahead(person, player.place) {
                            person.walker.turn_back();
                            self.town.daily_watch.turned_back += 1;
                        } else {
                            continue;
                        }
                        Topic::WaryGreeting
                    }
                    Stance::Friend if is_free && away_m < rules.hails_within_m => {
                        Topic::FriendGreeting
                    }
                    Stance::Friend => continue,
                };
                let is_quiet = player
                    .said
                    .as_ref()
                    .is_none_or(|(_, until)| *until < seconds);
                if is_quiet && person.hailed != Some(*peer) {
                    person.hailed = Some(*peer);
                    let line = say(&person.identity, &topic);
                    let said = format!("{}: {line}", super::given(&person.identity));
                    player.said = Some((said, seconds + CALLS_FOR_S));
                    self.town.daily_watch.hailed += 1;
                    if stance != Stance::Wary {
                        person.waves();
                    }
                    self.noise
                        .make(NoiseKind::Says, person.place.to_ecef(), 0.0);
                }
            }
        }
    }

    /// Has whoever of the town is nearest to a player, and free, call something out to them.
    /// Returns whether anybody did.
    pub(in crate::play::server) fn calls_out_to(
        &mut self,
        peer: PeerId,
        line: &str,
        within_m: f64,
        seconds: f64,
    ) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let is_quiet = (player.said.as_ref()).is_none_or(|(_, until)| *until < seconds);
        let near = (self.town.people.iter())
            .filter(|person| person.is_free())
            .map(|person| {
                (
                    person.place.to_ecef().distance(player.place.to_ecef()),
                    person,
                )
            })
            .filter(|(away_m, _)| *away_m < within_m)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (true, Some((_, person))) = (is_quiet, near) else {
            return false;
        };
        let said = format!("{}: {line}", super::given(&person.identity));
        player.said = Some((said, seconds + CALLS_FOR_S));
        self.noise
            .make(NoiseKind::Says, person.place.to_ecef(), 0.0);
        true
    }

    /// Has those near somebody a player does harm to remember it.
    pub(super) fn witnessed(&mut self, peer: PeerId, victim: u64) {
        let (daily, regard) = (self.town.daily, self.town.regard);
        let at = self.town.people.iter().find(|person| person.id == victim);
        let (Some(at), Some(player)) = (at.map(|person| person.place), self.players.get_mut(&peer))
        else {
            return;
        };
        for person in &mut self.town.people {
            // Whoever is indoors or on the ground themselves sees nothing of it.
            if person.id == victim
                || person.composure.is_down()
                || person.is_indoors()
                || person.hired.is_some()
                || apart(at, person.place).0 > daily.sees_within_m
            {
                continue;
            }
            // Seeing it again makes nobody more wary than they are.
            if person
                .news
                .is_none_or(|news| news.what != Seen::Harm || news.is_told)
            {
                player.regard.note(person.id, Deed::Saw, &regard);
                self.town.daily_watch.saw += 1;
            }
            person.hears_of(Seen::Harm, false, daily.speaks_of_it_s);
        }
    }

    /// Has two who have talked know what the other one knows.
    pub(super) fn pass_on(&mut self, talks: &[(u64, u64)]) {
        let (daily, regard) = (self.town.daily, self.town.regard);
        for (one, other) in talks {
            for (from, to) in [(*one, *other), (*other, *one)] {
                for player in self.players.values_mut() {
                    let is_news = player.regard.tell(from, to, &regard);
                    self.town.daily_watch.told += u32::from(is_news);
                }
                let mut people = self.town.people.iter();
                let news = people.find(|person| person.id == from);
                let news = news.and_then(|person| person.news);
                // What goes round by word of mouth ends with whoever was told.
                let Some(news) = news.filter(|news| !news.is_told) else {
                    continue;
                };
                let mut people = self.town.people.iter_mut();
                if let Some(person) = people.find(|person| person.id == to) {
                    person.hears_of(news.what, true, daily.speaks_of_it_s);
                }
            }
        }
    }

    /// What somebody of a number has seen or was told of, as they say it.
    pub(super) fn news_of(&self, id: u64) -> Option<String> {
        let person = self.town.people.iter().find(|person| person.id == id)?;
        let news = person.news?;
        let topic = Topic::MyDay {
            activity: ow_agents::Activity::Leisure,
            news: Some((news.what, news.is_told)),
            has_shopped: false,
        };
        Some(say(&person.identity, &topic))
    }

    /// What somebody of a number says of themselves when they are asked, at an hour of the day.
    pub(super) fn day_of(&self, id: u64, hour: f64, seconds: f64) -> Option<String> {
        let person = self.town.people.iter().find(|person| person.id == id)?;
        let is_working_day = self.is_working_day(seconds);
        let activity = match activity_at(&person.identity, hour, is_working_day) {
            ow_agents::Activity::Commute if hour > HOMEWARD_FROM_HOUR => ow_agents::Activity::Home,
            activity => activity,
        };
        let topic = Topic::MyDay {
            activity,
            news: person.news.map(|news| (news.what, news.is_told)),
            has_shopped: person.has_bought(),
        };
        let line = say(&person.identity, &topic);
        Some(match self.company_said_by(id) {
            Some(company) => format!("{line} {company}"),
            None => line,
        })
    }
}

/// Whether a place is before somebody rather than behind them.
fn is_ahead(person: &Person, at: Geodetic) -> bool {
    let to = LocalFrame::at(person.place).to_local(at.to_ecef());
    let (east, north) = (to.x, -to.z);
    let far_m = hypot(east, north).max(1e-6);
    (east * person.heading_rad.sin() + north * person.heading_rad.cos()) / far_m > 0.3
}
