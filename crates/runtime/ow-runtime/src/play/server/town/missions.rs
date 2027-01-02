//! Missions: longer jobs that somebody on the street offers, with people to
//! deal with and more than one way to end.
//!
//! What a mission is and where a player is in it is the business of
//! [`ow_scenario`]. Here its people are put into the world as townspeople who
//! have a part to play, its things are put down, and what it does to the
//! world is done. One player at a time takes a mission on, and whoever offers
//! it is busy until it is over or dropped. Their friends are on it with them:
//! the mission stands with whoever took it on, who leads, and the others look
//! at it there.
//!
//! A mission that a player made and begins themselves is one of these that
//! nobody offers: see [`made`].

mod calls;
mod deeds;
mod escort;
mod made;

use super::company::on_foot;
use super::work::{roughly, way};
use super::{
    Panel, REACH_HEIGHT_M, TALK_REACH_M, Town, apart, apart_within, offset, page_after, page_of,
};
use crate::play::Digest;
use crate::play::server::equipment::lying_look;
use crate::play::server::offered::{Sight, THING_M};
use crate::play::server::phone::Page;
use crate::play::server::{DECK_WAIT_TICKS, PlayConfig, PlayServer, Player, deck_under};
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Composure, Deed};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::Vec3;
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_scenario::{
    Checkpoint, Effect, Goal, Known, KnownMember, MissionRules, Observation, Past, Pose, Runner,
    Scenario, ScenarioEvent, Went,
};
use ow_session::{
    Appearance, KeptDone, KeptMember, KeptMission, KeptMissions, KeptPlace, KeptPose,
    PrimitiveShape,
};
use ow_sound::NoiseKind;
use ow_weather::{WeatherKind, WeatherModel};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(in crate::play::server) use deeds::Hands;

/// How near a player whoever offers a mission is put out, and how far from
/// every player they are taken away again, in metres.
const OUT_WITHIN_M: f64 = 150.0;
const GONE_BEYOND_M: f64 = 220.0;
/// How far from every player whoever offers a mission and walks about is before they are found
/// where they belong again, in metres.
const HOME_UNSEEN_M: f64 = 60.0;
/// How near something that lies about is to be picked up, in metres.
const THING_REACH_M: f64 = 2.5;
/// How large something that lies about is shown, in metres, and its colour:
/// larger than a ring is, to be found by eye.
const THING_LOOK: Appearance = Appearance::Primitive {
    shape: PrimitiveShape::Sphere,
    size: Vec3::new(0.22, 0.22, 0.22),
    color: [1.0, 0.72, 0.12, 1.0],
};
/// How far beside a player whoever goes along with them is put out, in metres.
const BESIDE_M: f64 = 1.2;
/// How far from where they belong whoever offers a mission may stand and need
/// not go back there, in metres.
const AT_HOME_M: f64 = 6.0;
/// How near a player must come for whoever offers a mission to look at them, in metres, and how
/// fast people turn to whom they talk to, in radians per second.
const LOOKS_WITHIN_M: f64 = 9.0;
const TURNS_RAD_S: f64 = 3.5;
/// How long a player is told how a mission ended, in seconds.
const ENDING_FOR_S: f64 = 14.0;
/// How long something said to a player is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// The most missions a phone lists, by the lines it has.
const JOBS_LISTED: usize = 6;

/// What somebody in a mission is doing.
#[derive(Debug, Clone, PartialEq)]
enum Does {
    /// Standing where they are.
    Stands,
    /// Walking to these places, a latitude and a longitude in degrees each.
    Goes(VecDeque<(f64, f64)>),
    /// Going along with the player.
    Follows,
    /// Going for this of the mission's objects, to break it.
    Raids(usize),
    /// Going after this other of its cast, to frighten them.
    Menaces(usize),
}

/// Where somebody in a mission is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    /// The place; its height counts for nothing.
    at: Geodetic,
    heading_rad: f64,
    /// About how high what they stand on is, in metres above the ellipsoid;
    /// `None` for the ground.
    deck_m: Option<f64>,
}

/// Somebody who has a part in a mission.
#[derive(Debug, Clone, PartialEq)]
struct Role {
    /// The number they are known by among the townspeople.
    id: u64,
    /// The number of who they are, whichever mission they are in: what they look like, and
    /// what they think of a player. It is the same for all missions of one story.
    own: u64,
    /// Where they are; `None` while they are not in the world.
    spot: Option<Spot>,
    does: Does,
    /// Whom they go along with, if it is not whoever took the mission on.
    leader: Option<PeerId>,
    /// How they are while they stand.
    pose: Pose,
    harmed: bool,
    lost: bool,
    /// How many ticks they have waited for what they are to stand on.
    waited: u32,
    /// How they look about for whoever follows them.
    wary: deeds::Wary,
    /// How long ago they last struck what they are after, in seconds.
    strikes_s: f64,
    /// How fast they are carried along, while they are brought somewhere in a vehicle.
    ride: escort::Ride,
}

/// A mission that somebody in the town offers, or that a player made and began.
struct Offer {
    scenario: Scenario,
    /// What tells it from any other.
    course: u32,
    /// The items it names.
    items: Vec<String>,
    /// Who offers it, by their place in its cast; `None` for one that a player made, which is
    /// theirs from its beginning and never offered.
    giver: Option<usize>,
    /// Told apart from the same mission that somebody else is on: 0 for one that is offered.
    salt: u64,
    /// Whether whoever offers it by phone rings at once, as it is what the session is for.
    rings_at_once: bool,
    /// Whether it has the weather be as it wants.
    holds_sky: bool,
    /// Who is on it, or is being asked.
    by: Option<PeerId>,
    cast: Vec<Role>,
    things: Vec<Option<Entity>>,
    objects: Vec<Option<deeds::Put>>,
    /// Whom the giver has called out to.
    hailed: BTreeSet<PeerId>,
    watch: MissionState,
}

/// How a mission stands, for checks and tools.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MissionState {
    /// The word it is known by.
    pub id: String,
    /// Whether somebody is on it.
    pub is_on: bool,
    /// How many friends of theirs are on it with them.
    pub friends: usize,
    /// The step they are at, counted from 0.
    pub step: Option<usize>,
    /// Which answers can be given to the talk that is open, by their number in
    /// it.
    pub answers: Vec<usize>,
    /// Where each of its people is, if they are in the world.
    pub cast: Vec<Option<Geodetic>>,
    /// Which of them go along with the player.
    pub along: Vec<bool>,
    /// How it last ended, by the number of the ending.
    pub ended: Option<usize>,
    /// Why it went wrong, each time that it did.
    pub failures: Vec<String>,
    /// What it asks for now: of the step, its tasks that are open, and its other ways on.
    pub asked: Vec<Goal>,
    /// What each of those who are on it has to do, whoever took it on first: what the step asks,
    /// or the task of theirs.
    pub tasks: Vec<Option<Goal>>,
    /// How many of the tasks of the step are done.
    pub tasks_done: usize,
    /// How whole each of its objects is, from 0 to 1.
    pub objects: Vec<f64>,
    /// The points of each team.
    pub scores: Vec<i64>,
    /// Which of the teams each of those who are on it is in, by its number.
    pub sides: Vec<usize>,
    /// Which of its people are after an object.
    pub raids: Vec<bool>,
    /// Whom each of its people is after, by their number in the cast.
    pub menaces: Vec<Option<usize>>,
    /// How much heart each of its people has left, from 0 to 1.
    pub hearts: Vec<f64>,
    /// Which of its people have one of the players in sight.
    pub sees: Vec<bool>,
    /// Whether the phone of anybody rings because of it.
    pub rings: bool,
}

/// How the missions of a world stand, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MissionWatch {
    /// Each of them.
    pub missions: Vec<MissionState>,
}

/// The missions of a world.
pub(in crate::play::server) struct Missions {
    pub(in crate::play::server) rules: MissionRules,
    offers: Vec<Offer>,
    /// What the weather was held to, if to anything, before a mission had it be as it wants.
    sky_before: Option<Option<WeatherKind>>,
}

/// The mission a player is on, or is being asked about.
#[derive(Debug, Clone)]
pub(in crate::play::server) struct OnMission {
    index: usize,
    runner: Runner,
    /// Whether they have taken it on.
    begun: bool,
    news: Vec<ScenarioEvent>,
    /// Where the player was at the last checkpoint, and which way they faced.
    from: (Geodetic, f64),
    /// How its people were then.
    cast: Vec<Role>,
    /// What the weather was held to then.
    sky: Option<WeatherKind>,
    /// Where the player was before, for one they were taken to the start of and have not
    /// stood at yet.
    came_from: Option<Geodetic>,
    /// The second of play it began at.
    since_s: f64,
    /// Everybody on it as they were counted last, whoever took it on first.
    all: Vec<PeerId>,
}

/// What somebody has to do with the mission of a friend who took it on.
#[derive(Debug, Clone, Copy)]
struct With {
    /// Who took it on.
    lead: PeerId,
    /// Where they were at the last checkpoint, and which way they faced.
    from: (Geodetic, f64),
}

/// What a player has to do with missions.
#[derive(Debug, Clone, Default)]
pub(in crate::play::server) struct Jobs {
    on: Option<OnMission>,
    /// The friend whose mission they are on as well.
    with: Option<With>,
    /// What they did in the last tick, for that mission.
    seen: Option<Observation>,
    /// The mission of a friend they gave up, and are not taken into again.
    stays_out: Option<usize>,
    /// The missions they have been through, and how each went.
    past: Past,
    /// Those of them they asked to do once more.
    again: BTreeSet<String>,
    /// Whoever rings them up, and what was written to them.
    calls: calls::Calls,
    /// The one they look for whoever offers.
    seeks: Option<usize>,
    /// How the last one ended: its title, the ending, and the second of play
    /// it is shown until.
    ending: Option<(String, String, f64)>,
    /// What a mission that a player made lent them, and how many of each.
    lent: BTreeMap<String, u32>,
    /// The mission that a player made which they were last told they are on.
    told_made: Option<String>,
    /// Which of those on a mission they are: 0 for whoever took it on.
    who: usize,
    /// The team they are on, by its number in the mission.
    side: usize,
    /// What they have their hands full with.
    hands: Hands,
}

/// What a player has to do for work they have taken on.
pub(in crate::play::server) struct WorkTold {
    pub(super) title: String,
    pub(super) text: String,
    /// Where it is, if it is somewhere.
    pub(super) at: Option<Geodetic>,
}

/// What a player is told of what there is to do.
pub(in crate::play::server) struct Task {
    pub(in crate::play::server) title: String,
    pub(in crate::play::server) text: String,
    pub(in crate::play::server) progress: f32,
    /// The step, counted from 1, and how many there are: 0 where nobody can
    /// say.
    pub(in crate::play::server) step: (u16, u16),
}

impl Task {
    /// The same, or what the script of a mod keeps before the player if there is nothing for
    /// them to do.
    pub(in crate::play::server) fn or_board(
        self,
        board: impl FnOnce() -> Option<(String, String)>,
    ) -> Self {
        if !self.text.is_empty() || self.step.1 > 0 {
            return self;
        }
        match board() {
            Some((title, text)) => Self {
                title,
                text,
                progress: 0.0,
                step: (0, 0),
            },
            None => self,
        }
    }
}

/// What the weather is held to, if to anything.
fn held_kind(model: &WeatherModel) -> Option<WeatherKind> {
    let fixed = model.rules().fixed;
    (fixed >= 0.0)
        .then(|| WeatherKind::from_number(fixed.round().clamp(0.0, 255.0) as u8))
        .flatten()
}

fn fold(value: u64) -> u32 {
    (value ^ value >> 32) as u32
}

/// The number a member of a cast is known by: the same in every session, so
/// that they remember a player.
/// `salt` tells apart those of one mission that several players are on, and is 0 for none.
/// For a whole story its name stands in place of the mission's.
fn number_of(mission: &str, member: &str, salt: u64) -> u64 {
    let mut digest = Digest::new();
    digest.text(mission);
    digest.text(member);
    if salt != 0 {
        digest.text(&salt.to_string());
    }
    digest.value()
}

impl Offer {
    /// A mission that somebody offers.
    fn new(scenario: Scenario) -> Option<Self> {
        let giver = scenario.offered_by()?;
        Some(Self::of(scenario, Some(giver), 0))
    }

    fn of(scenario: Scenario, giver: Option<usize>, salt: u64) -> Self {
        let mut digest = Digest::new();
        digest.text(&scenario.to_text());
        let mut offer = Self {
            course: fold(digest.value()),
            items: scenario
                .items_named()
                .into_iter()
                .map(str::to_owned)
                .collect(),
            giver,
            salt,
            rings_at_once: false,
            holds_sky: false,
            by: None,
            cast: Vec::new(),
            things: vec![None; scenario.plot.things.len()],
            objects: vec![None; scenario.plot.objects.len()],
            hailed: BTreeSet::new(),
            watch: MissionState {
                id: scenario.id.clone(),
                ..MissionState::default()
            },
            scenario,
        };
        offer.cast = offer.at_first(false);
        offer
    }

    /// Where a member of the cast belongs.
    fn home(&self, member: usize) -> Option<Spot> {
        let member = self.scenario.plot.cast.get(member)?;
        Some(Spot {
            at: Geodetic::from_degrees(member.latitude_deg, member.longitude_deg, 0.0),
            heading_rad: member.heading_deg.to_radians(),
            deck_m: member.deck_m,
        })
    }

    /// The cast before anything has happened: whoever offers it and, once it
    /// has `begun`, all who are there from the start.
    fn at_first(&self, begun: bool) -> Vec<Role> {
        let cast = &self.scenario.plot.cast;
        let story = &self.scenario.plot.story;
        let whole = if story.is_empty() {
            &self.scenario.id
        } else {
            story
        };
        // Who rings somebody up stands nowhere for it.
        let stands = self.giver.filter(|_| !self.scenario.is_offered_by_phone());
        (cast.iter().enumerate())
            .map(|(index, member)| {
                let is_there = Some(index) == stands || begun && !member.later;
                Role {
                    id: number_of(&self.scenario.id, &member.id, self.salt),
                    own: number_of(whole, &member.id, 0),
                    spot: self.home(index).filter(|_| is_there),
                    does: Does::Stands,
                    leader: None,
                    pose: Pose::Stands,
                    harmed: false,
                    lost: false,
                    waited: 0,
                    wary: deeds::Wary::default(),
                    strikes_s: 0.0,
                    ride: None,
                }
            })
            .collect()
    }

    fn giver_at(&self) -> Option<Geodetic> {
        let giver = self.giver?;
        let role = self.cast.get(giver)?;
        role.spot.or_else(|| self.home(giver)).map(|it| it.at)
    }

    fn giver_name(&self) -> &str {
        let giver = self.giver.and_then(|it| self.scenario.plot.cast.get(it));
        giver.map_or("", |member| &member.name)
    }
}

impl Missions {
    /// The missions of a session, which is for the one whose word is `given`, if for any.
    pub(in crate::play::server) fn new(
        rules: MissionRules,
        config: &PlayConfig,
        given: Option<&str>,
    ) -> Self {
        let offers = (config.missions.iter().cloned())
            .filter_map(Offer::new)
            .map(|mut offer| {
                offer.rings_at_once = given == Some(offer.scenario.id.as_str());
                offer
            });
        Self {
            rules,
            offers: offers.collect(),
            sky_before: None,
        }
    }

    /// Whether there is a mission that anybody offers.
    pub(in crate::play::server) fn has_any(&self) -> bool {
        self.rules.enabled >= 0.5 && !self.offers.is_empty()
    }

    /// Notes that a player harmed somebody who has a part in what they are on. `peer` is
    /// whoever took that on.
    pub(super) fn note_harm(&mut self, peer: PeerId, id: u64) {
        let offers = self.offers.iter_mut().filter(|it| it.by == Some(peer));
        for role in offers.flat_map(|offer| &mut offer.cast) {
            role.harmed |= role.id == id;
        }
    }

    /// Which mission a number belongs to somebody of, and who of its cast they
    /// are.
    fn who(&self, id: u64) -> Option<(usize, usize)> {
        self.offers.iter().enumerate().find_map(|(index, offer)| {
            let member = offer.cast.iter().position(|role| role.id == id)?;
            Some((index, member))
        })
    }
}

impl Jobs {
    /// Whether a player is told at a second of play how their last mission ended.
    pub(super) fn is_told_ending(&self, seconds: f64) -> bool {
        (self.ending.as_ref()).is_some_and(|(.., until_s)| seconds < *until_s)
    }

    /// What was kept of somebody's missions, but for the one they are on.
    pub(in crate::play::server) fn kept(done: &[KeptDone]) -> Self {
        let mut past = Past::default();
        for it in done {
            let went = Went {
                ending: it.ending.clone(),
                notes: it.notes.iter().cloned().collect(),
            };
            past.went(&it.id, went);
        }
        Self {
            past,
            ..Self::default()
        }
    }

    /// Whether they have been through a mission and did not ask for it again.
    fn is_done_with(&self, mission: &str) -> bool {
        self.past.of(mission).is_some() && !self.again.contains(mission)
    }

    /// The mission they have taken on.
    fn begun(&self) -> Option<&OnMission> {
        self.on.as_ref().filter(|on| on.begun)
    }
}

impl Player {
    /// Takes in what they did in a tick, for what they are on: a mission comes
    /// before what the session is about, which waits.
    pub(in crate::play::server) fn did(&mut self, seen: &Observation) {
        let seen = &Observation {
            stunt: self.stunts.next_done(),
            ..*seen
        };
        if self.jobs.with.is_some() {
            self.jobs.seen = Some(*seen);
            return;
        }
        match self.jobs.on.as_mut().filter(|on| on.begun) {
            Some(on) => {
                let news = on.runner.observe(seen);
                on.news.extend(news);
            }
            None => {
                let news = self.runner.observe(seen);
                self.news.extend(news);
            }
        }
    }

    /// Where there is to be a marker for them, who are `on` this mission or else have `work`:
    /// a latitude and a longitude in degrees.
    pub(in crate::play::server) fn marked(
        &self,
        on: Option<&OnMission>,
        work: Option<&WorkTold>,
        missions: &Missions,
    ) -> Option<(f64, f64)> {
        if let Some(on) = on {
            return on.runner.marker_for(self.jobs.who);
        }
        let sought = self.jobs.seeks.and_then(|index| missions.offers.get(index));
        if let Some(at) = sought.and_then(Offer::giver_at) {
            return Some((at.latitude_deg(), at.longitude_deg()));
        }
        if let Some(at) = work.and_then(|work| work.at) {
            return Some((at.latitude_deg(), at.longitude_deg()));
        }
        let (latitude_deg, longitude_deg, _) = self.runner.target()?;
        Some((latitude_deg, longitude_deg))
    }

    /// What they, who are `on` this mission, are told there is to do, at a second of play.
    /// What there is to do for `work` comes after a mission.
    pub(in crate::play::server) fn task(
        &self,
        on: Option<&OnMission>,
        work: Option<WorkTold>,
        seconds: f64,
    ) -> Task {
        let here = (self.place.latitude_deg(), self.place.longitude_deg());
        if let Some(on) = on {
            let step = on.runner.current_step().map_or(0, |step| step as u16 + 1);
            return Task {
                title: on.runner.scenario().title.clone(),
                text: on.runner.told_to(self.jobs.who, here.0, here.1),
                progress: on.runner.progress() as f32,
                step: (step, 0),
            };
        }
        let ending = self.jobs.ending.as_ref();
        if let Some((title, text, _)) = ending.filter(|(.., until_s)| seconds < *until_s) {
            return Task {
                title: title.clone(),
                text: text.clone(),
                progress: 1.0,
                step: (0, 0),
            };
        }
        if let Some(work) = work {
            return Task {
                title: work.title,
                text: work.text,
                progress: 0.0,
                step: (0, 0),
            };
        }
        let runner = &self.runner;
        Task {
            title: runner.scenario().title.clone(),
            text: runner.told(here.0, here.1),
            progress: runner.progress() as f32,
            step: (
                runner.current_step().map_or(0, |step| step as u16 + 1),
                runner.scenario().steps.len() as u16,
            ),
        }
    }
}

impl PlayServer {
    /// The mission a player is on: their own, or that of the friend they are on it with.
    pub(in crate::play::server) fn on_mission<'a>(
        &'a self,
        player: &'a Player,
    ) -> Option<&'a OnMission> {
        match player.jobs.with {
            Some(with) => self.players.get(&with.lead)?.jobs.begun(),
            None => player.jobs.begun(),
        }
    }

    /// The same, or the one they are being asked about.
    fn on_job<'a>(&'a self, player: &'a Player) -> Option<&'a OnMission> {
        self.on_mission(player).or(player.jobs.on.as_ref())
    }

    /// Whoever took on the mission that a player is on: they themselves where it is theirs.
    pub(super) fn lead_of(&self, peer: PeerId) -> PeerId {
        let with = self.players.get(&peer).and_then(|it| it.jobs.with);
        with.map_or(peer, |with| with.lead)
    }

    /// Everybody on the mission that one of them took on, whoever did so first.
    fn on_together(&self, lead: PeerId) -> Vec<PeerId> {
        let others = self.players.iter().filter(|(_, player)| {
            let with = player.jobs.with;
            with.is_some_and(|with| with.lead == lead)
        });
        std::iter::once(lead)
            .chain(others.map(|(peer, _)| *peer))
            .collect()
    }

    /// How the world of a mission stands for one of those who are on it: they carry its
    /// things together, and each has their own money.
    fn known_in(&self, lead: PeerId, index: usize, asks: &Player) -> Option<Known> {
        let offer = self.missions.offers.get(index)?;
        let all = self.on_together(lead);
        let all: Vec<&Player> = (all.iter())
            .filter_map(|peer| self.players.get(peer))
            .collect();
        let mut known = known_by(offer, &all, asks.inventory.money_cents);
        for (role, member) in offer.cast.iter().zip(&mut known.cast) {
            member.outside =
                role.does == Does::Follows && role.spot.is_some() && !self.town.sits_along(role.id);
        }
        Some(known)
    }

    /// Whether a player could be on the mission of a friend.
    fn is_free_to_join(&self, player: &Player) -> bool {
        player.jobs.on.is_none()
            && player.jobs.with.is_none()
            && player.chosen.is_none()
            && !player.runner.scenario().timing.is_timed()
    }

    /// Has friends who come near somebody on a mission be on it with them, and those who are
    /// friends no more not.
    fn gather_friends(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let within_m = self.missions.rules.joins_within_m;
        let mut parted = Vec::new();
        let mut joined = Vec::new();
        for (peer, player) in &self.players {
            if let Some(with) = player.jobs.with {
                let lead = self.players.get(&with.lead);
                let is_on = lead.is_some_and(|it| it.jobs.begun().is_some());
                if !is_on || !self.friends.are(*peer, with.lead) {
                    parted.push(*peer);
                }
                continue;
            }
            if !player.world_known || !self.is_free_to_join(player) {
                continue;
            }
            joined.extend(self.friends.of(*peer).iter().find_map(|(friend, _)| {
                let lead = self.players.get(friend)?;
                let on = lead.jobs.begun()?;
                let may = player.jobs.stays_out != Some(on.index)
                    && apart(player.place, lead.place).0 <= within_m;
                may.then_some((*peer, *friend))
            }));
        }
        for peer in parted {
            self.parts_from_lead(peer);
        }
        for (peer, lead) in joined {
            self.join_mission(peer, lead, seconds);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a player joins the mission of a friend",
            );
        }
    }

    /// Puts a player on the mission of a friend.
    fn join_mission(&mut self, peer: PeerId, lead: PeerId, seconds: f64) {
        let on = self.players.get(&lead).and_then(|it| it.jobs.begun());
        let Some(title) = on.map(|on| on.runner.scenario().title.clone()) else {
            return;
        };
        let side = self.side_for(lead);
        let team = (self.players.get(&lead)).and_then(|it| {
            let teams = &it.jobs.begun()?.runner.scenario().plot.teams;
            Some(teams.get(side)?.name.clone())
        });
        let names = [(peer, lead), (lead, peer)]
            .map(|(one, other)| self.friends.name(one, other).to_owned());
        if let Some(player) = self.players.get_mut(&peer) {
            player.jobs.with = Some(With {
                lead,
                from: (player.place, player.character.facing_rad),
            });
            player.jobs.seen = None;
            player.jobs.stays_out = None;
            player.jobs.seeks = None;
            player.jobs.ending = None;
            player.jobs.side = side;
            let mut words = format!("You are on this with {}: {title}", names[0]);
            if let Some(team) = team {
                words = format!("{words}  Your team: {team}");
            }
            player.said = Some((words, seconds + TOLD_FOR_S));
        }
        if let Some(player) = self.players.get_mut(&lead) {
            let words = format!("{} is on this with you: {title}", names[1]);
            player.said = Some((words, seconds + TOLD_FOR_S));
        }
    }

    /// The team with the fewest of those on a mission, for somebody who joins them.
    fn side_for(&self, lead: PeerId) -> usize {
        let on = self.players.get(&lead).and_then(|it| it.jobs.begun());
        let teams = on.map_or(0, |on| on.runner.scenario().plot.teams.len());
        let sides: Vec<usize> = (self.on_together(lead).iter())
            .filter_map(|peer| Some(self.players.get(peer)?.jobs.side))
            .collect();
        (0..teams)
            .min_by_key(|team| sides.iter().filter(|side| *side == team).count())
            .unwrap_or(0)
    }

    /// Hands the mission of somebody who gives it up on to a friend who is on it with them.
    /// Returns whether there was one.
    fn pass_mission_on(&mut self, lead: PeerId, seconds: f64) -> bool {
        let Some(next) = self.on_together(lead).get(1).copied() else {
            return false;
        };
        let name = self.friends.name(next, lead).to_owned();
        let Some(mut on) = self.players.get_mut(&lead).and_then(|it| it.jobs.on.take()) else {
            return false;
        };
        let index = on.index;
        for player in self.players.values_mut() {
            if let Some(with) = player.jobs.with.as_mut().filter(|it| it.lead == lead) {
                with.lead = next;
            }
        }
        if let Some(player) = self.players.get_mut(&next) {
            if let Some(with) = player.jobs.with.take() {
                on.from = with.from;
            }
            player.jobs.on = Some(on);
            let words = format!("{name} leaves it to you.");
            player.said = Some((words, seconds + TOLD_FOR_S));
        }
        self.cast_follows(index, lead, next);
        if let Some(offer) = self.missions.offers.get_mut(index) {
            offer.by = Some(next);
        }
        self.stage.pass_props(lead, next);
        true
    }

    /// Has whoever of a mission went along with one of those who are on it go along with
    /// another, who takes it further, now and wherever it is gone back to.
    fn cast_follows(&mut self, index: usize, left: PeerId, next: PeerId) {
        let Some(offer) = self.missions.offers.get_mut(index) else {
            return;
        };
        let by = offer.by;
        let followed =
            |role: &&mut Role| role.does == Does::Follows && role.leader.or(by) == Some(left);
        for role in offer.cast.iter_mut().filter(followed) {
            role.leader = Some(next);
            if let Some(person) = self.town.somebody(role.id) {
                person.plays_a_part(Some(next));
            }
        }
        let on = self
            .players
            .get_mut(&next)
            .and_then(|it| it.jobs.on.as_mut());
        let kept = on.into_iter().flat_map(|on| &mut on.cast);
        for role in kept.filter(followed) {
            role.leader = Some(next);
        }
    }

    /// Has a player be on the mission of a friend no more. Whoever of it went along with them
    /// goes along with the friend, or nobody could ever bring them where they are to go.
    fn parts_from_lead(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(with) = player.jobs.with.take() else {
            return;
        };
        if player.panel == Panel::Job {
            player.panel = Panel::Closed;
        }
        let on = (self.players.get(&with.lead)).and_then(|it| it.jobs.begun());
        if let Some(index) = on.map(|on| on.index) {
            self.cast_follows(index, peer, with.lead);
        }
    }

    /// Whether a player may be offered this of the missions.
    fn may_take_on(&self, peer: PeerId, player: &Player, index: usize) -> bool {
        let Some(offer) = self.missions.offers.get(index) else {
            return false;
        };
        self.missions.rules.enabled >= 0.5
            && offer.by.is_none_or(|by| by == peer)
            && self.is_free_to_join(player)
            && !player.jobs.is_done_with(&offer.scenario.id)
            && offer.scenario.may_follow(&player.jobs.past)
            && self.is_here(offer)
    }

    /// Whether a mission is offered in the part of the map this server has.
    fn is_here(&self, offer: &Offer) -> bool {
        let has = |area: &ow_session::ServerArea, at: Geodetic| {
            area.contains(at.latitude_rad, at.longitude_rad)
        };
        let home = offer.giver.and_then(|giver| offer.home(giver));
        home.is_some_and(|spot| {
            self.config.area.is_none_or(|area| has(&area, spot.at))
                && !self.ceded.iter().any(|area| has(area, spot.at))
        })
    }

    /// Whether somebody of a mission's cast stands near enough to a player to
    /// talk to.
    fn is_beside(&self, player: &Player, index: usize, member: usize, within_m: f64) -> bool {
        let role = self.missions.offers.get(index);
        let Some(id) = role.and_then(|it| it.cast.get(member)).map(|role| role.id) else {
            return false;
        };
        self.town.people.iter().any(|person| {
            person.id == id
                && person.has_part()
                && !person.composure.is_down()
                && apart_within(player.place, person.place, within_m)
                    .is_some_and(|(_, up)| up.abs() <= REACH_HEIGHT_M)
        })
    }

    /// Something of the mission a player is on that they are to pick up and
    /// that is within reach.
    fn thing_near(&self, player: &Player) -> Option<usize> {
        let on = self.on_mission(player)?;
        let things = &self.missions.offers.get(on.index)?.scenario.plot.things;
        (things.iter().enumerate())
            .filter(|(index, _)| on.runner.thing(*index) == (false, true))
            .find(|(_, thing)| {
                let at = Geodetic::from_degrees(
                    thing.latitude_deg,
                    thing.longitude_deg,
                    player.place.height_m,
                );
                apart(player.place, at).0 <= THING_REACH_M
            })
            .map(|(index, _)| index)
    }

    /// Whom of the cast the mission a player is on has them talk to, if they
    /// stand by them.
    fn talks_to<'a>(&'a self, player: &'a Player) -> Option<&'a str> {
        let on = self.on_mission(player)?;
        let spoken = on.runner.talk().filter(|it| !it.talk.by_phone)?;
        let cast = &on.runner.scenario().plot.cast;
        let name = &cast.get(spoken.member)?.name;
        self.is_beside(player, on.index, spoken.member, TALK_REACH_M)
            .then_some(name)
    }

    /// The mission that somebody beside a player offers them.
    fn offered_to(&self, peer: PeerId, player: &Player) -> Option<usize> {
        (0..self.missions.offers.len()).find(|index| {
            self.may_take_on(peer, player, *index)
                && (self.missions.offers.get(*index).and_then(|it| it.giver))
                    .is_some_and(|giver| self.is_beside(player, *index, giver, TALK_REACH_M))
        })
    }

    /// Whoever offers a player a mission.
    pub(in crate::play::server) fn giver_sight(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<Sight> {
        let offer = self.missions.offers.get(self.offered_to(peer, player)?)?;
        self.town.person_sight(offer.cast.get(offer.giver?)?.id)
    }

    /// The use control where the mission a player is on has something for it.
    pub(in crate::play::server) fn use_mission(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer).filter(|it| on_foot(it)) else {
            return false;
        };
        if self.talks_to(player).is_some() {
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = Panel::Job;
            }
            return true;
        }
        let thing = self.thing_near(player);
        if thing.is_none() {
            return self.use_object(peer);
        }
        let lead = self.lead_of(peer);
        let who = self.who_on(lead, peer);
        let on = self
            .players
            .get_mut(&lead)
            .and_then(|it| it.jobs.on.as_mut());
        if let (Some(thing), Some(on)) = (thing, on) {
            on.runner.pick_up(thing, who);
        }
        thing.is_some()
    }

    /// The use control by somebody who offers a mission: they say what it is
    /// about.
    pub(in crate::play::server) fn use_offer(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer).filter(|it| on_foot(it)) else {
            return false;
        };
        let Some(index) = self.offered_to(peer, player) else {
            return false;
        };
        self.asks(peer, index)
    }

    /// Has whoever offers a mission ask a player, who is free for it, whether they take it on.
    fn asks(&mut self, peer: PeerId, index: usize) -> bool {
        let (Some(offer), Some(player)) = (
            self.missions.offers.get_mut(index),
            self.players.get_mut(&peer),
        ) else {
            return false;
        };
        offer.by = Some(peer);
        offer.hailed.insert(peer);
        let mut runner = Runner::new(offer.scenario.clone());
        runner.remember(player.jobs.past.clone());
        runner.know(known_by(offer, &[player], player.inventory.money_cents));
        player.jobs.on = Some(OnMission {
            index,
            runner,
            begun: false,
            news: Vec::new(),
            from: (player.place, player.character.facing_rad),
            cast: Vec::new(),
            sky: None,
            came_from: None,
            since_s: 0.0,
            all: Vec::new(),
        });
        player.jobs.seeks = None;
        // What they called out has been answered.
        player.said = None;
        player.panel = Panel::Job;
        true
    }

    /// What the use control would do for the mission a player is on.
    pub(in crate::play::server) fn mission_prompt(&self, player: &Player) -> Option<String> {
        if player.panel != Panel::Closed || !on_foot(player) {
            return None;
        }
        if let Some(name) = self.talks_to(player) {
            return Some(format!("Press E to talk to {name}"));
        }
        let Some(thing) = self.thing_near(player) else {
            return self.deed_prompt(player);
        };
        let on = self.on_mission(player)?;
        let thing = on.runner.scenario().plot.things.get(thing)?;
        Some(format!("Press E to pick up {}", thing.name))
    }

    /// Whom or what those words are about.
    pub(in crate::play::server) fn mission_sight(&self, player: &Player) -> Option<Sight> {
        let on = self.on_mission(player)?;
        let offer = self.missions.offers.get(on.index)?;
        if self.talks_to(player).is_some() {
            let member = on.runner.talk()?.member;
            return self.town.person_sight(offer.cast.get(member)?.id);
        }
        let Some(thing) = self.thing_near(player) else {
            return self.deed_sight(player);
        };
        let thing = offer.scenario.plot.things.get(thing)?;
        let foot = Geodetic::from_degrees(
            thing.latitude_deg,
            thing.longitude_deg,
            player.place.height_m,
        );
        Some(Sight::spot(foot, 0.0, THING_M))
    }

    /// What the use control would do by somebody who offers a mission.
    pub(in crate::play::server) fn offer_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        if player.panel != Panel::Closed || !on_foot(player) {
            return None;
        }
        let offer = self.missions.offers.get(self.offered_to(peer, player)?)?;
        Some(format!("Press E to talk to {}", offer.giver_name()))
    }

    /// The lines of a talk in a mission: who it is, what they say and what can
    /// be answered.
    pub(super) fn job_lines(&self, player: &Player) -> Vec<String> {
        let Some(on) = self.on_job(player) else {
            return Vec::new();
        };
        let lead = self.missions.offers.get(on.index).and_then(|it| it.by);
        let known = lead.and_then(|lead| self.known_in(lead, on.index, player));
        let talk = known.and_then(|known| on.runner.talk_with(&known));
        let Some(spoken) = talk else {
            return Vec::new();
        };
        let talk = spoken.talk;
        let cast = &on.runner.scenario().plot.cast;
        let speaker = cast.get(spoken.member);
        let mut lines = vec![speaker.map_or("", |it| &it.name).to_owned()];
        lines.extend(spoken.says.iter().map(|line| (*line).to_owned()));
        let answers = (spoken.answers.iter()).filter_map(|index| talk.answers.get(*index));
        lines.extend(
            (1..)
                .zip(answers)
                .map(|(line, it)| format!("{line} {}", it.text)),
        );
        let away = if talk.by_phone {
            "0 Hang up"
        } else {
            "0 Walk away"
        };
        lines.push(away.to_owned());
        lines
    }

    /// The last line of what somebody in a mission says to a player who talks to
    /// them, and where they stand, or where the player's phone is.
    pub(in crate::play::server) fn told_in_job<'a>(
        &'a self,
        player: &'a Player,
    ) -> Option<(Geodetic, &'a str)> {
        let on = (self.on_job(player)).filter(|_| player.panel == Panel::Job)?;
        let spoken = on.runner.talk()?;
        let last = spoken.says.last().copied()?;
        if spoken.talk.by_phone {
            return Some((player.place, last));
        }
        let role = self
            .missions
            .offers
            .get(on.index)?
            .cast
            .get(spoken.member)?;
        Some((role.spot?.at, last))
    }

    /// The number of whoever a player speaks with on the phone in a mission, if they do.
    pub(in crate::play::server) fn on_call(&self, player: &Player) -> Option<u64> {
        let on = (self.on_job(player)).filter(|_| player.panel == Panel::Job)?;
        let spoken = on.runner.talk().filter(|spoken| spoken.talk.by_phone)?;
        let cast = &self.missions.offers.get(on.index)?.cast;
        Some(cast.get(spoken.member)?.own)
    }

    /// Whether the talk that a player has open in a mission goes on.
    pub(super) fn is_in_talk(&self, player: &Player) -> bool {
        let Some(on) = self.on_job(player) else {
            return false;
        };
        on.runner.talk().is_some_and(|spoken| {
            if spoken.talk.by_phone {
                self.may_ring(player)
            } else {
                self.is_beside(player, on.index, spoken.member, super::PANEL_REACH_M)
            }
        })
    }

    /// The player gives the answer on this line of the open talk.
    pub(super) fn answer_job(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let lead = self.lead_of(peer);
        let known = self.players.get(&peer).and_then(|player| {
            let index = self.on_job(player)?.index;
            self.known_in(lead, index, player)
        });
        let on = self
            .players
            .get_mut(&lead)
            .and_then(|it| it.jobs.on.as_mut());
        let (Some(known), Some(on)) = (known, on) else {
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = Panel::Closed;
            }
            return;
        };
        on.runner.know(known);
        let spoken = on.runner.talk();
        let answer = spoken.and_then(|spoken| {
            let answer = spoken.answers.get(line).copied()?;
            Some((answer, spoken.talk.by_phone.then_some(spoken.member)))
        });
        let Some((answer, rang)) = answer else {
            return;
        };
        let news = on.runner.answer(answer);
        on.news.extend(news);
        let (index, begun) = (on.index, on.begun);
        let refused = on.news.contains(&ScenarioEvent::Left);
        // It is answered for all who listen.
        for one in self.on_together(lead) {
            if let Some(player) = self.players.get_mut(&one)
                && (one == peer || player.panel == Panel::Job)
            {
                player.panel = Panel::Closed;
            }
        }
        if !begun {
            if refused {
                self.release(peer);
                return;
            }
            self.begin_mission(peer, index, context);
        }
        self.take_mission_news(lead, peer, context);
        // Whoever has more to say goes on.
        let goes_on = (self.players.get(&peer)).is_some_and(|player| {
            self.talks_to(player).is_some() || rang.is_some() && self.rings_from(player) == rang
        });
        if let Some(player) = self.players.get_mut(&peer).filter(|_| goes_on) {
            player.panel = Panel::Job;
        }
    }

    /// Frees a mission a player was only being asked about.
    fn release(&mut self, peer: PeerId) {
        if let Some(on) = self.players.get_mut(&peer).and_then(|it| it.jobs.on.take()) {
            if let Some(offer) = self.missions.offers.get_mut(on.index) {
                offer.by = None;
            }
            self.hung_up(peer, on.index);
        }
    }

    /// A player takes on the mission they were asked about.
    fn begin_mission(&mut self, peer: PeerId, index: usize, context: &mut ServerContext<'_>) {
        let (Some(offer), Some(player)) = (
            self.missions.offers.get_mut(index),
            self.players.get_mut(&peer),
        ) else {
            return;
        };
        // Whoever offered it stays as they stand, if they do.
        let mut cast = offer.at_first(true);
        let stood = offer
            .giver
            .filter(|_| !offer.scenario.is_offered_by_phone());
        let giver = stood.unwrap_or(usize::MAX);
        if let (Some(role), Some(stood)) = (cast.get_mut(giver), offer.cast.get(giver)) {
            role.clone_from(stood);
        }
        offer.cast = cast;
        offer.by = Some(peer);
        offer.watch.ended = None;
        offer.watch.failures.clear();
        player.jobs.ending = None;
        player.jobs.seeks = None;
        player.jobs.side = 0;
        player.jobs.calls.forget_ring();
        let held = held_kind(&self.weather_model);
        if let Some(on) = &mut player.jobs.on {
            on.begun = true;
            on.sky = held;
            on.since_s = context.clock.simulated_seconds();
            on.cast.clone_from(&offer.cast);
            on.from = (player.place, player.character.facing_rad);
        }
        let props = offer.scenario.props.clone();
        let line = format!("a player takes on the mission \"{}\"", offer.scenario.title);
        context.ports.telemetry.log(Severity::Info, "play", &line);
        self.stage.add_props(peer, &props);
    }

    /// Does what has happened in the mission that `peer` took on, where `doer` brought it
    /// about.
    fn take_mission_news(&mut self, peer: PeerId, doer: PeerId, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(on) = &mut player.jobs.on else {
            return;
        };
        let news = std::mem::take(&mut on.news);
        if news.is_empty() {
            return;
        }
        let index = on.index;
        let mut went_wrong = false;
        // What its ending hands over is for good.
        let ended = news.iter().enumerate().find_map(|(at, event)| match event {
            ScenarioEvent::Ended(ending) => {
                let ending = on.runner.scenario().plot.endings.get(*ending);
                Some(at - ending.map_or(0, |it| it.effects.len()).min(at))
            }
            _ => None,
        });
        let all = self.on_together(peer);
        let mut by = doer;
        for (at, event) in news.into_iter().enumerate() {
            match event {
                ScenarioEvent::By(0) => by = doer,
                ScenarioEvent::By(who) => by = all.get(who).copied().unwrap_or(doer),
                ScenarioEvent::StepDone(_) | ScenarioEvent::Finished(_) | ScenarioEvent::Again => {}
                ScenarioEvent::Does(effect) => {
                    let is_end = ended.is_some_and(|from| at >= from);
                    self.does(peer, by, index, (&effect, is_end), seconds);
                }
                ScenarioEvent::Failed(reason) => {
                    self.mission_went_wrong(peer, index, &reason, context);
                    went_wrong = true;
                }
                ScenarioEvent::Ended(ending) => {
                    self.mission_ended(peer, index, ending, seconds, context);
                    return;
                }
                ScenarioEvent::Left => {
                    self.free_mission(peer, context);
                    return;
                }
            }
        }
        // Where it goes on from if it goes wrong.
        let (Some(offer), Some(player)) =
            (self.missions.offers.get(index), self.players.get_mut(&peer))
        else {
            return;
        };
        let here = (player.place, player.character.facing_rad);
        let held = held_kind(&self.weather_model);
        if let Some(on) = &mut player.jobs.on
            && !went_wrong
            && player.world_known
            && *on.runner.checkpoint() == on.runner.now()
        {
            on.from = here;
            on.sky = held;
            on.cast.clone_from(&offer.cast);
            for player in self.players.values_mut() {
                let here = (player.place, player.character.facing_rad);
                if let Some(with) = player.jobs.with.as_mut().filter(|it| it.lead == peer) {
                    with.from = here;
                }
            }
        }
    }

    /// Does one thing that a mission does to its world. What is paid out goes to all who are
    /// on it, and what is handed over to whoever is `doer`: with a mission that a player made
    /// only until it is over, but for what its `is_end` hands them.
    fn does(
        &mut self,
        lead: PeerId,
        doer: PeerId,
        index: usize,
        (effect, is_end): (&Effect, bool),
        seconds: f64,
    ) {
        match effect {
            Effect::Weather(_) | Effect::Hour(_) | Effect::Happen(_) => {
                self.stirs_world(index, effect, seconds);
                return;
            }
            Effect::Tell(line) => {
                for peer in self.on_together(lead) {
                    if let Some(player) = self.players.get_mut(&peer) {
                        player.said = Some((line.clone(), seconds + TOLD_FOR_S));
                    }
                }
                return;
            }
            Effect::Message(member, text) => {
                let offer = self.missions.offers.get(index);
                let from = offer.and_then(|it| it.scenario.plot.cast.get(*member));
                let Some(words) = from.map(|from| format!("{}: {text}", from.name)) else {
                    return;
                };
                for peer in self.on_together(lead) {
                    if let Some(player) = self.players.get_mut(&peer) {
                        player.jobs.calls.write(words.clone());
                    }
                }
                return;
            }
            _ => {}
        }
        let all = self.on_together(lead);
        let Some(offer) = self.missions.offers.get_mut(index) else {
            return;
        };
        let catalogue = &self.town.catalogue;
        // Who does something else from now on, if anybody does.
        let mut from_now: Option<(usize, Does)> = None;
        match effect {
            Effect::Pay(cents) => {
                let paid = if *cents > 0 { all.as_slice() } else { &[doer] };
                for peer in paid {
                    if let Some(player) = self.players.get_mut(peer) {
                        player.inventory.money_cents += cents;
                    }
                }
            }
            Effect::Give(item, count) => {
                if let Some(player) = self.players.get_mut(&doer) {
                    player.inventory.bring([(item.as_str(), *count)], catalogue);
                    if offer.giver.is_none() && !is_end {
                        *player.jobs.lent.entry(item.clone()).or_default() += count;
                    }
                }
            }
            // Where there are fewer they give what they have.
            Effect::Take(item, count) => {
                let mut owed = *count;
                let others = all.iter().filter(|peer| **peer != doer);
                for peer in std::iter::once(&doer).chain(others) {
                    if let Some(player) = self.players.get_mut(peer) {
                        let gives = player.inventory.count(item).min(owed);
                        let _ = player.inventory.remove(item, gives);
                        owed -= gives;
                        if let Some(lent) = player.jobs.lent.get_mut(item) {
                            *lent = lent.saturating_sub(gives);
                        }
                    }
                }
            }
            Effect::Follow(member) => from_now = Some((*member, Does::Follows)),
            Effect::Stay(member) => from_now = Some((*member, Does::Stands)),
            Effect::Send(member, latitude_deg, longitude_deg) => {
                let was = offer.cast.get(*member).map(|role| role.does.clone());
                let mut places = match was {
                    Some(Does::Goes(places)) => places,
                    _ => VecDeque::new(),
                };
                places.push_back((*latitude_deg, *longitude_deg));
                from_now = Some((*member, Does::Goes(places)));
            }
            Effect::Pose(member, pose) => {
                if let Some(role) = offer.cast.get_mut(*member) {
                    role.pose = *pose;
                }
            }
            Effect::Come(member) => {
                let home = offer.home(*member);
                if let Some(role) = offer.cast.get_mut(*member) {
                    role.spot = role.spot.or(home);
                }
            }
            Effect::Go(member) => {
                if let Some(role) = offer.cast.get_mut(*member) {
                    role.spot = None;
                    role.does = Does::Stands;
                    role.pose = Pose::Stands;
                    if let Some(person) = self.town.somebody(role.id) {
                        person.is_let_go();
                    }
                }
            }
            // What came of it is not forgotten with it.
            Effect::Thank(member) | Effect::Wrong(member) => {
                let deed = match effect {
                    Effect::Thank(_) => Deed::Helped,
                    _ => Deed::Harmed,
                };
                let Some(role) = offer.cast.get(*member) else {
                    return;
                };
                for peer in &all {
                    if let Some(player) = self.players.get_mut(peer) {
                        player.regard.note(role.own, deed, &self.town.regard);
                    }
                }
            }
            // The runner keeps those, and the others are done above.
            Effect::Raid(member, object) => from_now = Some((*member, Does::Raids(*object))),
            Effect::Menace(member, whom) => from_now = Some((*member, Does::Menaces(*whom))),
            Effect::Mark(_)
            | Effect::Score(_)
            | Effect::Break(_)
            | Effect::Tell(_)
            | Effect::Message(..)
            | Effect::Weather(_)
            | Effect::Hour(_)
            | Effect::Happen(_) => {}
        }
        if let Some((member, does)) = from_now
            && let Some(role) = offer.cast.get_mut(member)
        {
            role.does = does;
            role.leader = Some(doer);
            role.pose = Pose::Stands;
            let follows = role.does == Does::Follows;
            if let Some(person) = self.town.somebody(role.id) {
                person.plays_a_part(follows.then_some(doer));
            }
        }
    }

    /// Takes everybody of a mission out of the world.
    fn clear_cast(&mut self, index: usize, context: &mut ServerContext<'_>) {
        let Some(offer) = self.missions.offers.get(index) else {
            return;
        };
        let ids: Vec<u64> = offer.cast.iter().map(|role| role.id).collect();
        for id in ids {
            self.town
                .take_away(id, context.world, context.ports.physics.as_mut());
        }
    }

    fn clear_things(&mut self, index: usize, context: &mut ServerContext<'_>) {
        if let Some(offer) = self.missions.offers.get_mut(index) {
            for thing in offer.things.iter_mut().filter_map(Option::take) {
                context.world.despawn(thing);
            }
        }
    }

    /// A mission went wrong: it is as it was at the last checkpoint.
    fn mission_went_wrong(
        &mut self,
        peer: PeerId,
        index: usize,
        reason: &str,
        context: &mut ServerContext<'_>,
    ) {
        let stays_m = self.missions.rules.stays_within_m;
        self.clear_cast(index, context);
        let (Some(offer), Some(player)) = (
            self.missions.offers.get_mut(index),
            self.players.get_mut(&peer),
        ) else {
            return;
        };
        let Some(on) = &player.jobs.on else {
            return;
        };
        offer.cast.clone_from(&on.cast);
        if offer.holds_sky {
            self.weather_model.hold(on.sky);
        }
        offer.watch.failures.push(reason.to_owned());
        let line = format!(
            "the mission \"{}\" went wrong for a player: {reason}",
            offer.scenario.title
        );
        context.ports.telemetry.log(Severity::Info, "play", &line);
        for one in self.on_together(peer) {
            let Some(player) = self.players.get_mut(&one) else {
                continue;
            };
            let own = player.jobs.on.as_ref().map(|on| on.from);
            let from = player.jobs.with.map(|with| with.from).or(own);
            let Some((from, heading_rad)) = from else {
                continue;
            };
            if player.panel == Panel::Job || one == peer {
                player.panel = Panel::Closed;
            }
            let (away_m, up_m) = apart(player.place, from);
            if away_m > stays_m || up_m.abs() > stays_m {
                self.let_go_of(one, context);
                if let Some(player) = self.players.get_mut(&one) {
                    player.deck_m = Some(from.height_m);
                }
                self.put_at(one, from, heading_rad);
            }
        }
        self.put_back_props(Some(peer), self.config.ocean.level_m(), context);
        // Everybody stands where they stood, and is not looked for where it went wrong.
        let known = (self.players.get(&peer)).and_then(|player| self.known_in(peer, index, player));
        let on = (self.players.get_mut(&peer)).and_then(|player| player.jobs.on.as_mut());
        if let (Some(on), Some(known)) = (on, known) {
            on.runner.know(known);
        }
    }

    /// What came before a mission in its story, as it went for whoever took it on.
    fn before_in_story(&self, lead: PeerId, index: usize) -> Past {
        let mut before = Past::default();
        let Some(offer) = self.missions.offers.get(index) else {
            return before;
        };
        let (own, story) = (&offer.scenario.id, &offer.scenario.plot.story);
        let Some(player) = self.players.get(&lead).filter(|_| !story.is_empty()) else {
            return before;
        };
        for (id, went) in player.jobs.past.all().filter(|(id, _)| id != own) {
            let mut offers = self.missions.offers.iter().map(|it| &it.scenario);
            if offers.any(|it| it.id == id && it.plot.story == *story) {
                before.went(id, went.clone());
            }
        }
        before
    }

    /// A mission is over.
    fn mission_ended(
        &mut self,
        peer: PeerId,
        index: usize,
        ending: usize,
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) {
        let all = self.on_together(peer);
        let on = self.players.get(&peer).and_then(|it| it.jobs.on.as_ref());
        let went = on.and_then(|on| on.runner.went());
        // One that a player made is not taken for one of its name that is offered.
        let offered = |offers: &[Offer], id: &str| {
            let mut offers = offers.iter().filter(|it| it.giver.is_some());
            offers.any(|it| it.scenario.id == id)
        };
        let is_known = self.missions.offers.get(index).is_some_and(|it| {
            it.giver.is_some() || !offered(&self.missions.offers, &it.scenario.id)
        });
        let came_before = self.before_in_story(peer, index);
        if let Some(offer) = self.missions.offers.get_mut(index) {
            offer.watch.ended = Some(ending);
            let scenario = &offer.scenario;
            if let Some(ending) = scenario.plot.endings.get(ending) {
                let until_s = seconds + ENDING_FOR_S;
                for peer in &all {
                    let Some(player) = self.players.get_mut(peer) else {
                        continue;
                    };
                    if let Some(went) = went.as_ref().filter(|_| is_known) {
                        let jobs = &mut player.jobs;
                        let is_asked = jobs.on.is_some() || jobs.again.remove(&scenario.id);
                        jobs.past
                            .went_with(&scenario.id, went.clone(), is_asked, &came_before);
                        jobs.again.remove(&scenario.id);
                    }
                    let told = (scenario.title.clone(), ending.text.clone(), until_s);
                    player.jobs.ending = Some(told);
                }
                let line = format!(
                    "a player finished the mission \"{}\": {}",
                    scenario.title, ending.id
                );
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
        }
        self.tell_made_over(&all, index, Some(ending), context);
        self.free_mission(peer, context);
    }

    /// Has a player give up the mission they are on. Friends who are on it with them go on;
    /// where there are none it is offered again.
    pub(in crate::play::server) fn drop_mission(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) {
        let on = self
            .players
            .get(&peer)
            .and_then(|player| player.jobs.begun());
        if let Some(on) = on {
            let line = format!(
                "a player dropped the mission \"{}\"",
                on.runner.scenario().title
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        let index = (self.players.get(&peer))
            .and_then(|player| self.on_mission(player))
            .map(|on| on.index);
        let is_passed_on = self.pass_mission_on(peer, context.clock.simulated_seconds());
        if !is_passed_on {
            self.free_mission(peer, context);
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.jobs.stays_out = index;
            if player.panel == Panel::Job {
                player.panel = Panel::Closed;
            }
        }
    }

    /// The same for somebody who leaves the session, and leaves the mission to their friends.
    pub(in crate::play::server) fn leave_mission(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) {
        self.pass_mission_on(peer, context.clock.simulated_seconds());
        self.free_mission(peer, context);
    }

    /// Whatever a player was on is offered again: its people go about their
    /// day, and what it put out goes.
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
        for index in 0..self.missions.offers.len() {
            let Some(offer) = self.missions.offers.get_mut(index) else {
                continue;
            };
            if offer.by != Some(peer) {
                continue;
            }
            offer.by = None;
            // Whoever kept out of it may be in on it another time.
            for player in self.players.values_mut() {
                player.jobs.stays_out = player.jobs.stays_out.filter(|it| *it != index);
            }
            let fresh = offer.at_first(false);
            let giver = (offer.giver.and_then(|giver| fresh.get(giver)))
                .and_then(|role| Some((role.id, role.spot?)));
            for role in &offer.cast {
                let Some(person) = self.town.somebody(role.id) else {
                    continue;
                };
                let is_at_home = giver.is_some_and(|(id, spot)| {
                    id == role.id && apart(spot.at, person.place).0 < AT_HOME_M
                });
                if is_at_home && role.spot.is_some() {
                    person.plays_a_part(None);
                } else {
                    person.is_let_go();
                }
            }
            offer.cast = fresh;
            self.let_sky_go(index);
            self.clear_things(index, context);
            self.clear_objects(index, context);
            self.leave_props(peer);
        }
    }

    /// Puts a player back on the mission they were on where they were before.
    pub(in crate::play::server) fn go_on_with(
        &mut self,
        peer: PeerId,
        kept: KeptMission,
        context: &mut ServerContext<'_>,
    ) {
        let offers = self.missions.offers.iter_mut().enumerate();
        let found = offers
            .filter(|(_, it)| it.scenario.id == kept.id)
            .find(|(_, it)| {
                it.course == kept.course && it.by.is_none() && it.cast.len() == kept.cast.len()
            });
        let (Some((index, offer)), Some(player)) = (found, self.players.get_mut(&peer)) else {
            let line = format!("the mission {:?} cannot be gone on with here", kept.id);
            context.ports.telemetry.log(Severity::Info, "play", &line);
            return;
        };
        let mut cast = offer.at_first(true);
        for (role, kept) in cast.iter_mut().zip(kept.cast) {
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
        offer.cast = cast;
        offer.by = Some(peer);
        let mut runner = Runner::new(offer.scenario.clone());
        runner.remember(player.jobs.past.clone());
        runner.go_on_from(Checkpoint::from_kept(
            kept.step as usize,
            kept.marks,
            kept.taken.into_iter().map(|it| it as usize).collect(),
        ));
        let place = kept.place;
        let from = Geodetic::new(place.latitude_rad, place.longitude_rad, place.height_m);
        for (member, role) in offer.cast.iter_mut().enumerate() {
            if let Some(object) = runner.raids(member) {
                role.does = Does::Raids(object);
            }
            if let Some(whom) = runner.menaces(member) {
                role.does = Does::Menaces(whom);
            }
        }
        player.jobs.on = Some(OnMission {
            index,
            runner,
            begun: true,
            news: Vec::new(),
            from: (from, place.heading_rad),
            cast: offer.cast.clone(),
            sky: None,
            came_from: None,
            since_s: context.clock.simulated_seconds(),
            all: Vec::new(),
        });
        let props = offer.scenario.props.clone();
        self.stage.add_props(peer, &props);
    }

    /// What is kept of a player's missions: the one they are on as it was at
    /// its last checkpoint, or as it is now if they go on with it at once.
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
        let on = player.jobs.begun().and_then(|on| {
            let offer = self.missions.offers.get(on.index)?;
            // One that a player made is known here by nothing but them.
            offer.giver?;
            let now = on.runner.now();
            let (at, cast, (place, heading_rad)) = if at_once {
                let here = (player.place, player.character.facing_rad);
                (&now, &offer.cast, here)
            } else {
                (on.runner.checkpoint(), &on.cast, on.from)
            };
            Some(KeptMission {
                id: offer.scenario.id.clone(),
                course: offer.course,
                step: at.step as u32,
                marks: at.kept_words(),
                taken: at.taken.iter().map(|it| *it as u32).collect(),
                place: kept_place(place, heading_rad),
                cast: cast.iter().map(kept_role).collect(),
            })
        });
        KeptMissions { done, on }
    }

    /// One tick of the missions.
    pub(in crate::play::server) fn step_missions(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        self.note_places();
        self.gather_friends(context);
        self.step_deeds(dt, context);
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            self.look_after_mission(peer, context);
        }
        self.ring_phones(dt, context);
        self.move_cast(dt, context);
        self.put_out_cast(context);
        self.put_out_things(context);
        self.hail_players(context.clock.simulated_seconds());
        self.watch_missions(context);
        self.look_after_made(context);
    }

    /// Writes down where everybody with a part is.
    fn note_places(&mut self) {
        let town = &self.town;
        let aboard = town.passengers.iter().map(|it| it.person());
        for person in town.people.iter().chain(aboard) {
            if !person.has_part() {
                continue;
            }
            let Some((index, member)) = self.missions.who(person.id) else {
                continue;
            };
            let offer = self.missions.offers.get_mut(index);
            let role = offer.and_then(|offer| offer.cast.get_mut(member));
            if let Some(spot) = role.and_then(|role| role.spot.as_mut()) {
                *spot = Spot {
                    at: person.place,
                    heading_rad: person.heading_rad,
                    deck_m: Some(person.place.height_m),
                };
            }
        }
    }

    /// Tells the mission a player is on how its world stands, and does what
    /// came of it.
    fn look_after_mission(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let loses_m = self.missions.rules.loses_beyond_m;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(on) = &player.jobs.on else {
            return;
        };
        let (index, begun) = (on.index, on.begun);
        // Whoever walks off while they are asked has not taken it on.
        if !begun && player.panel != Panel::Job {
            self.release(peer);
            return;
        }
        let Some(offer) = self.missions.offers.get_mut(index) else {
            return;
        };
        // They are lost once all who are on it are far from them.
        let is_there = player.world_known && !player.awaits_vehicle;
        let mut near = vec![player.place];
        let mut seen = Vec::new();
        player.jobs.who = 0;
        let mut sides = vec![player.jobs.side];
        let mut all = vec![peer];
        for (friend, player) in &mut self.players {
            if player.jobs.with.is_some_and(|with| with.lead == peer) {
                near.push(player.place);
                seen.push(player.jobs.seen.unwrap_or_default());
                player.jobs.who = seen.len();
                sides.push(player.jobs.side);
                all.push(*friend);
            }
        }
        for role in offer.cast.iter_mut().filter(|_| is_there) {
            let away_m = role.spot.map_or(0.0, |spot| {
                let away = near.iter().map(|place| apart(spot.at, *place).0);
                away.fold(f64::INFINITY, f64::min)
            });
            role.lost |= role.does == Does::Follows && away_m > loses_m;
        }
        let known = (self.players.get(&peer)).and_then(|player| self.known_in(peer, index, player));
        let on = self
            .players
            .get_mut(&peer)
            .and_then(|it| it.jobs.on.as_mut());
        if let (Some(on), Some(known)) = (on, known) {
            on.runner.know(known);
            if on.all != all {
                let was = all.iter().map(|one| on.all.iter().position(|it| it == one));
                on.runner.count_anew(&was.collect::<Vec<_>>());
                on.all = all;
            }
            on.runner.see_friends(seen, sides);
        }
        self.take_mission_news(peer, peer, context);
    }

    /// Whom each of those with a part who stand look at, by their number: whoever talks to
    /// them, or whoever they have called to and who comes near.
    fn looked_at(&self) -> BTreeMap<u64, Geodetic> {
        let mut looked_at = BTreeMap::new();
        for player in self.players.values() {
            let talk = (self.on_job(player)).filter(|_| player.panel == Panel::Job);
            let with = talk.and_then(|on| {
                let spoken = on.runner.talk().filter(|it| !it.talk.by_phone)?;
                Some((on.index, spoken.member))
            });
            for (index, offer) in self.missions.offers.iter().enumerate() {
                for (member, role) in offer.cast.iter().enumerate() {
                    let Some(spot) = role.spot else {
                        continue;
                    };
                    let talks = with == Some((index, member));
                    let awaits = offer.by.is_none() && Some(member) == offer.giver;
                    let is_near = apart(spot.at, player.place).0 <= LOOKS_WITHIN_M;
                    if talks || awaits && is_near && !looked_at.contains_key(&role.id) {
                        looked_at.insert(role.id, player.place);
                    }
                }
            }
        }
        looked_at
    }

    /// Has everybody with a part who is on their way somewhere go on, and those who stand turn
    /// to whom they have to do with.
    fn move_cast(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let looked_at = self.looked_at();
        let (raided, menaced) = (self.raided(), self.menaced());
        let sent_m_s = self.missions.rules.sent_walks_m_s;
        let after_m_s = self.missions.rules.menaces_walk_m_s;
        for person in &mut self.town.people {
            if !person.stays_in_part() || person.composure.is_down() || person.composure.is_held() {
                continue;
            }
            // They keep to their part, whatever goes on around them.
            person.composure = Composure::Calm;
            person.crossing = None;
            let role = (self.missions.who(person.id)).and_then(|(index, member)| {
                self.missions.offers.get_mut(index)?.cast.get_mut(member)
            });
            let Some(role) = role else {
                continue;
            };
            if let Some(back_rad) = role.looks_back() {
                // They stop and look who comes behind them.
                let (east, north) = back_rad.sin_cos();
                let frame = LocalFrame::at(person.place);
                let back = offset(&frame, east * 5.0, north * 5.0, person.place.height_m);
                person.poses = Pose::Stands;
                person.turn_toward(back, TURNS_RAD_S * dt, context.world);
                continue;
            }
            if matches!(role.does, Does::Raids(_)) {
                let to = raided.get(&person.id);
                if let Some(to) = to.and_then(|it| it.stand_from(person.place)) {
                    let pace = (sent_m_s / person.walker.speed_m_s.max(0.1)).max(1.0);
                    person.go_toward(to, dt * pace, &self.ground, context.world);
                }
                continue;
            }
            if matches!(role.does, Does::Menaces(_)) {
                person.poses = Pose::Stands;
                let to = menaced.get(&person.id);
                if let Some((to, near_m)) = to
                    && apart(person.place, *to).0 > *near_m
                {
                    let pace = (after_m_s / person.walker.speed_m_s.max(0.1)).max(0.1);
                    person.go_toward(*to, dt * pace, &self.ground, context.world);
                }
                continue;
            }
            let Does::Goes(places) = &mut role.does else {
                person.poses = role.pose;
                let whom = looked_at.get(&person.id);
                if let Some(whom) = whom.filter(|_| role.pose == Pose::Stands) {
                    person.turn_toward(*whom, TURNS_RAD_S * dt, context.world);
                }
                continue;
            };
            person.poses = Pose::Stands;
            let Some((latitude_deg, longitude_deg)) = places.front().copied() else {
                role.does = Does::Stands;
                continue;
            };
            let to = Geodetic::from_degrees(latitude_deg, longitude_deg, person.place.height_m);
            let pace = (sent_m_s / person.walker.speed_m_s.max(0.1)).max(1.0);
            if person.go_toward(to, dt * pace, &self.ground, context.world) {
                places.pop_front();
            }
        }
    }

    /// Where somebody or something can be put down: at a place, on the deck
    /// that is there if it is to be on one. `None` until that is known.
    fn footing(
        &self,
        at: Geodetic,
        deck_m: Option<f64>,
        waited: &mut u32,
        physics: &dyn PhysicsPort,
    ) -> Option<Geodetic> {
        let (latitude_rad, longitude_rad) = (at.latitude_rad, at.longitude_rad);
        if !self.ground.is_ready_at(latitude_rad, longitude_rad) {
            return None;
        }
        let near_m = deck_m.unwrap_or(f64::MAX / 4.0);
        let ground_m = self.ground.surface_m(latitude_rad, longitude_rad, near_m)?;
        let mut height_m = ground_m;
        if let Some(deck_m) = deck_m.filter(|deck_m| *deck_m > ground_m + 1.0) {
            match deck_under(physics, at, deck_m, ground_m) {
                Some(deck_m) => height_m = deck_m,
                None => {
                    let has_town = self.ground.has_town_around(latitude_rad, longitude_rad);
                    *waited += u32::from(has_town);
                    if *waited < DECK_WAIT_TICKS {
                        return None;
                    }
                }
            }
        }
        Some(Geodetic::new(latitude_rad, longitude_rad, height_m))
    }

    /// Puts out the people of the missions near players, and takes away those
    /// nobody has to do with and nobody sees.
    fn put_out_cast(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let is_on = self.missions.rules.enabled >= 0.5;
        for index in 0..self.missions.offers.len() {
            let Some(offer) = self.missions.offers.get(index) else {
                continue;
            };
            let (by, giver) = (offer.by, offer.giver);
            let is_offered = is_on && self.is_here(offer);
            // Nobody waits about for those who have all been through it.
            let id = &offer.scenario.id;
            let is_wanted = (self.players.values()).any(|player| !player.jobs.is_done_with(id));
            for member in 0..offer.cast.len() {
                let offer = self.missions.offers.get(index);
                let Some(role) = offer.and_then(|offer| offer.cast.get(member)) else {
                    continue;
                };
                let Some(spot) = role.spot else {
                    continue;
                };
                let (id, own) = (role.id, role.own);
                // Nobody knows yet how high the ground is where they belong.
                let away_m = (watchers.iter())
                    .map(|watcher| apart(Geodetic::from_ecef(*watcher), spot.at).0)
                    .fold(f64::MAX, f64::min);
                if let Some(person) = self.town.somebody(id) {
                    let is_done_with = by.is_none() && person.has_part();
                    let waits = by.is_none() && is_wanted && Some(member) == giver;
                    let is_lost = waits
                        && is_offered
                        && apart(person.place, spot.at).0 > HOME_UNSEEN_M
                        && watchers.iter().all(|watcher| {
                            apart(Geodetic::from_ecef(*watcher), person.place).0 > HOME_UNSEEN_M
                        });
                    if is_done_with && (away_m > GONE_BEYOND_M || !is_offered) || is_lost {
                        let physics = context.ports.physics.as_mut();
                        self.town.take_away(id, context.world, physics);
                    } else if is_done_with && !is_wanted {
                        person.is_let_go();
                    }
                    continue;
                }
                let may_come = by.is_some() || Some(member) == giver && is_offered && is_wanted;
                if !may_come {
                    continue;
                }
                let follows = role.does == Does::Follows;
                let mut waited = role.waited;
                let by = (role.leader)
                    .filter(|leader| self.players.contains_key(leader))
                    .or(by);
                let leader = by
                    .and_then(|peer| self.players.get(&peer))
                    .filter(|_| follows);
                let (at, heading_rad, deck_m) = match leader {
                    Some(player) if !player.world_known || player.awaits_vehicle => continue,
                    Some(player) => {
                        let heading_rad = player.character.facing_rad;
                        let (east, north) = heading_rad.sin_cos();
                        let at = offset(
                            &LocalFrame::at(player.place),
                            -east * BESIDE_M,
                            -north * BESIDE_M,
                            player.place.height_m,
                        );
                        (at, heading_rad, Some(player.place.height_m))
                    }
                    None if away_m > OUT_WITHIN_M => continue,
                    None => (spot.at, spot.heading_rad, spot.deck_m),
                };
                let physics = context.ports.physics.as_ref();
                let footing = self.footing(at, deck_m, &mut waited, physics);
                let offer = self.missions.offers.get_mut(index);
                let Some((role, name)) = offer.and_then(|offer| {
                    let name = &offer.scenario.plot.cast.get(member)?.name;
                    Some((offer.cast.get_mut(member)?, name))
                }) else {
                    continue;
                };
                role.waited = waited;
                let Some(at) = footing else {
                    continue;
                };
                let mut person = (self.town).someone_like(id, own, at, heading_rad, context.world);
                person.identity.name.clone_from(name);
                person.plays_a_part(by.filter(|_| follows));
                role.spot = Some(Spot {
                    at,
                    heading_rad,
                    deck_m: Some(at.height_m),
                });
                self.town.people.push(person);
            }
        }
    }

    /// Puts down what there is to pick up, and takes away what was.
    fn put_out_things(&mut self, context: &mut ServerContext<'_>) {
        for index in 0..self.missions.offers.len() {
            let Some(offer) = self.missions.offers.get(index) else {
                continue;
            };
            let on = offer.by.and_then(|peer| self.players.get(&peer));
            let on = on.and_then(|player| player.jobs.begun());
            for number in 0..offer.things.len() {
                let is_wanted = on.is_some_and(|on| !on.runner.thing(number).0);
                let entity = offer.things.get(number).copied().flatten();
                let change = match (entity, is_wanted) {
                    (Some(entity), false) => {
                        context.world.despawn(entity);
                        None
                    }
                    (None, true) => {
                        let Some(thing) = offer.scenario.plot.things.get(number) else {
                            continue;
                        };
                        let at =
                            Geodetic::from_degrees(thing.latitude_deg, thing.longitude_deg, 0.0);
                        let physics = context.ports.physics.as_ref();
                        let Some(at) = self.footing(at, thing.deck_m, &mut 0, physics) else {
                            continue;
                        };
                        let like = thing.like.as_ref();
                        let item = like.and_then(|like| self.town.catalogue.get(like));
                        let look = item.map_or(THING_LOOK, lying_look);
                        let up_m = match &look {
                            Appearance::Primitive { size, .. } => f64::from(size.y) * 0.5,
                            _ => 0.0,
                        };
                        let middle =
                            Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + up_m);
                        let transform = PlayServer::person_transform(middle, 0.0);
                        Some(spawn_replicated(context.world, transform, look).0)
                    }
                    _ => continue,
                };
                let offer = self.missions.offers.get_mut(index);
                if let Some(slot) = offer.and_then(|offer| offer.things.get_mut(number)) {
                    *slot = change;
                }
                break;
            }
        }
    }

    /// Whoever offers a mission calls out to a player who comes by.
    fn hail_players(&mut self, seconds: f64) {
        let within_m = self.missions.rules.hails_within_m;
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            for index in 0..self.missions.offers.len() {
                let (Some(offer), Some(player)) =
                    (self.missions.offers.get(index), self.players.get(&peer))
                else {
                    continue;
                };
                let by_phone = offer.scenario.is_offered_by_phone();
                let Some(giver) = offer.giver.filter(|_| !by_phone) else {
                    continue;
                };
                let hail = &offer.scenario.plot.hail;
                let is_silent = hail.is_empty() || offer.hailed.contains(&peer);
                if is_silent
                    || !on_foot(player)
                    || player.panel != Panel::Closed
                    || !self.may_take_on(peer, player, index)
                    || !self.is_beside(player, index, giver, within_m)
                {
                    continue;
                }
                let words = format!("{}: {hail}", offer.giver_name());
                let giver = offer.cast.get(giver).and_then(|it| it.spot);
                if let Some(spot) = giver {
                    self.noise.make(NoiseKind::Says, spot.at.to_ecef(), 0.0);
                }
                if let Some(offer) = self.missions.offers.get_mut(index) {
                    offer.hailed.insert(peer);
                }
                if let Some(player) = self.players.get_mut(&peer) {
                    player.said = Some((words, seconds + TOLD_FOR_S));
                }
            }
        }
    }

    /// Writes down how the missions stand, for checks and tools.
    fn watch_missions(&mut self, context: &mut ServerContext<'_>) {
        if self.missions.offers.is_empty() {
            return;
        }
        let missions = (self.missions.offers.iter_mut())
            .map(|offer| {
                let on = offer.by.and_then(|peer| self.players.get(&peer));
                let on = on.and_then(|player| player.jobs.on.as_ref());
                offer.watch.is_on = on.is_some_and(|on| on.begun);
                offer.watch.friends = (self.players.values())
                    .filter(|player| player.jobs.with.map(|with| with.lead) == offer.by)
                    .filter(|_| offer.by.is_some())
                    .count();
                offer.watch.step = on.and_then(|on| on.runner.current_step());
                offer.watch.answers = on
                    .and_then(|on| on.runner.talk())
                    .map_or_else(Vec::new, |spoken| spoken.answers);
                let id = &offer.scenario.id;
                offer.watch.rings = (self.players.values())
                    .any(|player| player.jobs.calls.ringing().is_some_and(|it| it == id));
                offer.watch.cast = (offer.cast.iter())
                    .map(|role| {
                        let is_out = self.town.somebody(role.id).is_some();
                        role.spot.filter(|_| is_out).map(|spot| spot.at)
                    })
                    .collect();
                let runner = on.filter(|on| on.begun).map(|on| &on.runner);
                offer.watch.asked = runner.map_or_else(Vec::new, Runner::asked);
                let all = offer.by.map_or_else(Vec::new, |lead| {
                    let others = self.players.iter().filter(|(_, player)| {
                        let with = player.jobs.with;
                        with.is_some_and(|with| with.lead == lead)
                    });
                    let others = others.map(|(peer, _)| *peer);
                    std::iter::once(lead).chain(others).collect::<Vec<_>>()
                });
                let whos = 0..all.len();
                offer.watch.tasks = runner.map_or_else(Vec::new, |runner| {
                    whos.map(|who| runner.goal_for(who)).collect()
                });
                offer.watch.sides = (all.iter())
                    .filter_map(|peer| Some(self.players.get(peer)?.jobs.side))
                    .collect();
                let raids = |role: &Role| matches!(role.does, Does::Raids(_));
                offer.watch.raids = offer.cast.iter().map(raids).collect();
                let after = |role: &Role| match role.does {
                    Does::Menaces(whom) => Some(whom),
                    _ => None,
                };
                offer.watch.menaces = offer.cast.iter().map(after).collect();
                let cast = 0..offer.cast.len();
                offer.watch.hearts = runner.map_or_else(Vec::new, |runner| {
                    cast.map(|member| runner.heart(member)).collect()
                });
                offer.watch.tasks_done = runner.map_or(0, |runner| {
                    runner
                        .tasks()
                        .iter()
                        .filter(|(_, is_done)| *is_done)
                        .count()
                });
                let objects = 0..offer.scenario.plot.objects.len();
                offer.watch.objects = runner.map_or_else(Vec::new, |runner| {
                    objects.map(|object| runner.whole(object)).collect()
                });
                offer.watch.scores = runner.map_or_else(Vec::new, Runner::scores);
                offer.watch.sees = offer.cast.iter().map(|role| role.wary.sees).collect();
                let follows = |role: &Role| role.does == Does::Follows;
                offer.watch.along = offer.cast.iter().map(follows).collect();
                offer.watch.clone()
            })
            .collect();
        context.world.insert_resource(MissionWatch { missions });
    }

    /// The lines of the phone's page of jobs.
    pub(in crate::play::server) fn jobs_lines(&self, player: &Player) -> Vec<String> {
        if let Some(on) = self.on_mission(player) {
            let title = &on.runner.scenario().title;
            let with = player.jobs.with.map(|with| self.name_of_player(with.lead));
            let mut lines = vec![with.map_or_else(
                || format!("You are on this: {title}"),
                |name| format!("You are on this with {name}: {title}"),
            )];
            let team = |team: usize| on.runner.scenario().plot.teams.get(team);
            let scores = (0..).zip(on.runner.scores());
            let scores: Vec<String> = scores
                .filter_map(|(it, points)| Some(format!("{}: {points}", team(it)?.name)))
                .collect();
            if let Some(own) = team(player.jobs.side) {
                lines.push(format!("Your team: {}", own.name));
                lines.push(scores.join(", "));
            }
            let choices = (1..).zip(on_job_choices(&on.runner));
            lines.extend(choices.map(|(line, choice)| format!("{line} {}", choice.words())));
            let room = JOB_LINES.saturating_sub(lines.len());
            // What is still to do comes first, where not all of it has room.
            let tasks = on.runner.tasks();
            let (done, open): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|(_, done)| *done);
            let words = |(text, done): (&str, bool)| {
                if done {
                    format!("Done: {text}")
                } else {
                    format!("To do: {text}")
                }
            };
            lines.extend(open.into_iter().chain(done).map(words).take(room));
            return lines;
        }
        let listed = self.jobs_listed(player);
        let past = (!self.what_came(player).is_empty()).then(|| PAST_WORDS.to_owned());
        if listed.is_empty() {
            let nobody = "Nobody has anything for you here.".to_owned();
            return std::iter::once(nobody).chain(past).collect();
        }
        let line = |(line, index): (usize, &usize)| {
            let offer = self.missions.offers.get(*index)?;
            let title = &offer.scenario.title;
            let is_joined = (offer.by).is_some_and(|by| self.leads_a_friend(by, player));
            if player.jobs.is_done_with(&offer.scenario.id) && !is_joined {
                return Some(format!("{line} {title}: done, do it again"));
            }
            // The player is on none, so whoever is on it is somebody else.
            if let Some(by) = offer.by.filter(|by| self.leads_a_friend(*by, player)) {
                let name = self.name_of_player(by);
                return Some(format!("{line} {title}: {name} is on it, join in"));
            }
            if offer.by.is_some() {
                return Some(format!("{line} {title}: somebody else is on it"));
            }
            if offer.scenario.is_offered_by_phone() {
                return Some(format!("{line} {title}: ring {}", offer.giver_name()));
            }
            let (far_m, compass) = way(player.place, offer.giver_at()?);
            Some(format!(
                "{line} {title}: {} to the {compass}",
                roughly(far_m)
            ))
        };
        (1..).zip(&listed).filter_map(line).chain(past).collect()
    }

    /// Whether somebody is on a mission that a player, a friend of theirs, could be on too.
    fn leads_a_friend(&self, lead: PeerId, player: &Player) -> bool {
        let is_on = (self.players.get(&lead)).is_some_and(|it| it.jobs.begun().is_some());
        let mut friends = self.friends.of(lead).iter();
        is_on
            && friends.any(|(friend, _)| {
                (self.players.get(friend)).is_some_and(|it| it.net_id == player.net_id)
            })
    }

    /// The missions a phone lists, the nearest to be done first.
    fn jobs_listed(&self, player: &Player) -> Vec<usize> {
        let mut listed: Vec<(bool, f64, usize)> = (self.missions.offers.iter().enumerate())
            .filter(|(_, offer)| {
                let joins = (offer.by).is_some_and(|by| self.leads_a_friend(by, player));
                self.is_here(offer) && (joins || offer.scenario.may_follow(&player.jobs.past))
            })
            .filter_map(|(index, offer)| {
                let is_done = player.jobs.is_done_with(&offer.scenario.id);
                let home = offer.home(offer.giver?)?;
                let by_phone = offer.scenario.is_offered_by_phone();
                let away_m = if by_phone {
                    0.0
                } else {
                    apart(player.place, home.at).0
                };
                Some((is_done, away_m, index))
            })
            .collect();
        listed.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        listed.truncate(JOBS_LISTED);
        listed.into_iter().map(|(.., index)| index).collect()
    }

    /// Acts on a line of the phone's page of jobs.
    pub(in crate::play::server) fn choose_job(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let lead = self.lead_of(peer);
        let on = self
            .players
            .get_mut(&lead)
            .and_then(|it| it.jobs.on.as_mut());
        let mut said = String::new();
        if let Some(on) = on.filter(|on| on.begun) {
            let choice = on_job_choices(&on.runner).get(line).copied();
            match choice {
                Some(OnJob::Back) => {
                    on.news.extend(on.runner.fail("Once more."));
                    if let Some(player) = self.players.get_mut(&peer) {
                        player.panel = Panel::Closed;
                    }
                    self.take_mission_news(lead, peer, context);
                    return;
                }
                Some(OnJob::GiveUp) => {
                    self.drop_mission(peer, context);
                    said = "Somebody else may want it, or you another day.".to_owned();
                }
                Some(OnJob::Another) => {
                    let who = self.who_on(lead, peer);
                    if let Some(runner) = self.runner_of(lead) {
                        runner.take_another_task(who);
                    }
                    if let Some(player) = self.players.get_mut(&peer) {
                        player.panel = Panel::Closed;
                    }
                    return;
                }
                Some(OnJob::OtherSide) => {
                    let sides = on.runner.scenario().plot.teams.len().max(1);
                    if let Some(player) = self.players.get_mut(&peer) {
                        player.jobs.side = (player.jobs.side + 1) % sides;
                    }
                }
                None => {}
            }
        } else {
            let listed = self.players.get(&peer).map(|it| self.jobs_listed(it));
            let index = listed.and_then(|listed| listed.get(line).copied());
            let offer = index.and_then(|index| self.missions.offers.get(index));
            let friend = offer.and_then(|offer| offer.by).filter(|by| {
                let player = self.players.get(&peer);
                player.is_some_and(|it| self.is_free_to_join(it) && self.leads_a_friend(*by, it))
            });
            if let Some(lead) = friend {
                self.join_mission(peer, lead, context.clock.simulated_seconds());
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Closed;
                }
                return;
            }
            if line == PAST_LINE {
                let page = Page::WhatCame(0);
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Phone { page, said };
                }
                return;
            }
            if let Some(index) = index.filter(|_| {
                offer.is_some_and(|it| it.scenario.is_offered_by_phone() && it.by.is_none())
            }) {
                self.ring_back(peer, index);
                return;
            }
            if let (Some(offer), Some(player)) = (offer, self.players.get_mut(&peer)) {
                player.jobs.again.insert(offer.scenario.id.clone());
                player.jobs.seeks = index;
                // That is all there is to do on the phone, and the way is before them.
                let words = format!("A marker shows where {} is.", offer.giver_name());
                let until = context.clock.simulated_seconds() + TOLD_FOR_S;
                player.said = Some((words, until));
                player.panel = Panel::Closed;
                return;
            }
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Phone {
                page: Page::Jobs,
                said,
            };
        }
    }
}

/// The line of the phone's page of jobs that leads to how those before went, by its number from
/// 0, and its words.
const PAST_LINE: usize = JOBS_LISTED;
const PAST_WORDS: &str = "7 What came of the others";

/// What somebody on a mission can do about it on their phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnJob {
    Back,
    GiveUp,
    /// Another of the tasks that are to be done side by side.
    Another,
    OtherSide,
}

impl OnJob {
    fn words(self) -> &'static str {
        match self {
            Self::Back => "Go back to where it last went well",
            Self::GiveUp => "Give it up",
            Self::Another => "See to another task",
            Self::OtherSide => "Go over to the other team",
        }
    }
}

/// How many lines the phone's page of jobs has at the most, without its last.
const JOB_LINES: usize = 9;

fn on_job_choices(runner: &Runner) -> Vec<OnJob> {
    let mut choices = vec![OnJob::Back, OnJob::GiveUp];
    if runner.tasks().iter().filter(|(_, done)| !done).count() > 1 {
        choices.push(OnJob::Another);
    }
    if !runner.scenario().plot.teams.is_empty() {
        choices.push(OnJob::OtherSide);
    }
    choices
}

/// How a mission's world stands for the players who are on it, one of whom has this much
/// money in cents.
fn known_by(offer: &Offer, players: &[&Player], money_cents: i64) -> Known {
    let member = |role: &Role| KnownMember {
        at: (role.spot).map(|spot| (spot.at.latitude_deg(), spot.at.longitude_deg())),
        goes: matches!(role.does, Does::Goes(_)),
        harmed: role.harmed,
        lost: role.lost,
        sees: role.wary.sees,
        outside: false,
    };
    let items = offer.items.iter();
    Known {
        cast: offer.cast.iter().map(member).collect(),
        money_cents,
        items: items
            .map(|item| {
                let counts = players.iter().map(|it| it.inventory.count(item));
                (item.clone(), counts.sum())
            })
            .collect(),
    }
}

fn kept_place(place: Geodetic, heading_rad: f64) -> KeptPlace {
    KeptPlace {
        latitude_rad: place.latitude_rad,
        longitude_rad: place.longitude_rad,
        height_m: place.height_m,
        heading_rad,
    }
}

fn kept_role(role: &Role) -> KeptMember {
    let place = role.spot.map(|spot| {
        // A height nobody knows is one that no deck is as low as.
        let height_m = spot.deck_m.unwrap_or(NO_DECK_M);
        let at = Geodetic::new(spot.at.latitude_rad, spot.at.longitude_rad, height_m);
        kept_place(at, spot.heading_rad)
    });
    let way = match &role.does {
        Does::Goes(places) => (places.iter())
            .map(|(north, east)| (north.to_radians(), east.to_radians()))
            .collect(),
        // Who is after something or somebody is kept with the steps of the mission.
        Does::Stands | Does::Follows | Does::Raids(_) | Does::Menaces(_) => Vec::new(),
    };
    KeptMember {
        place,
        follows: role.does == Does::Follows,
        pose: match role.pose {
            Pose::Stands => KeptPose::Stands,
            Pose::Dances => KeptPose::Dances,
        },
        way,
    }
}

/// The height that is kept of somebody who stands on the ground wherever that
/// is, in metres above the ellipsoid: lower than any.
const NO_DECK_M: f64 = -1.0e4;
