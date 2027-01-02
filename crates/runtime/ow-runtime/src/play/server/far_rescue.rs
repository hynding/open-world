//! Whoever is stuck on a cliff or carried out to sea, and those who fetch them.
//!
//! Now and then somebody near a player can get neither up nor down a cliff, or is carried
//! out by the sea. A helicopter comes from its base, stands in the air over them, lets one
//! of its crew down on a line, takes both up and puts them down on level ground. At sea a
//! boat comes and brings them to the beach. A player who is there first can bring them to
//! safety instead: on foot, swimming, in a boat, or with a helicopter and a line of their
//! own.
//!
//! The same crews come for players: for one who calls for help on the phone, for one who
//! is badly hurt where no ambulance can drive, and by day a lifeguard swims out to one who
//! is in trouble off a beach. Nobody dies of any of it.

pub(super) mod crew;
mod friend;
mod heights;
mod helper;
mod ladder;
mod ropes;
pub(super) mod spots;

use self::crew::{Crew, HELD_UP_M, Kind, bearing_rad, raised};
use self::heights::HighPlace;
use self::spots::{Shore, aside, direction_words};
use super::hurt::{Refuge, nearest};
use super::noise::winches_sound;
use super::rescue::SWIMS_FROM_M;
use super::town::apart;
use super::{PlayServer, Player};
use crate::sea::sea_map;
use crate::{ServerContext, spawn_replicated};
use ow_character::{Character, Mode};
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;
use ow_traffic::FarRescueRules;

/// How often the dice are thrown and it is looked who needs help, in ticks.
const EVERY_TICKS: u64 = 60;
/// Mixed into the seed of who gets stuck.
const STUCK_SALT: u64 = 0x0063_6c69_6666;
/// How near over somebody a helicopter stands still enough to let its line down: how far
/// off to the side, in metres, how fast, in metres per second, and how far from its height,
/// in metres.
const STILL_WITHIN_M: f64 = 1.4;
const STILL_M_S: f64 = 2.2;
const LEVEL_WITHIN_M: f64 = 2.5;
/// How much of its line is out when somebody on it is aboard, in metres.
const ABOARD_AT_M: f64 = 1.2;
/// How high over the ground a helicopter flies on its way, in metres, and from how near it
/// comes down.
const CRUISES_M: f64 = 60.0;
const COMES_DOWN_WITHIN_M: f64 = 90.0;
/// How near a boat takes somebody aboard and is where it wanted to be, in metres, and how
/// fast it goes then at most, in metres per second.
const ALONGSIDE_M: f64 = 3.4;
const ALONGSIDE_M_S: f64 = 3.0;
/// How near a lifeguard takes hold of somebody, in metres.
const GRABS_M: f64 = 1.4;
/// How far behind a lifeguard somebody in tow is, in metres.
const TOWED_BEHIND_M: f64 = 1.0;
/// How long a crew is given to come and to bring somebody back, in seconds.
const COMES_WITHIN_S: f64 = 150.0;
/// How long somebody badly hurt is aboard before they are in the hospital, in seconds.
const TO_HOSPITAL_S: f64 = 5.0;
/// How long a lifeguard whom nobody called waits beside a player, in seconds, and how
/// long none comes again unasked.
const WAITS_BESIDE_S: f64 = 25.0;
/// Whoever is stuck on a cliff calls for help once in so many ticks.
const CALLS_EVERY_TICKS: u64 = 260;
/// For how many ticks somebody high up holds their arms out to wave, and lets them down.
const WAVES_TICKS: u64 = 45;
const LEAVES_ALONE_S: f64 = 240.0;
/// The share of their health below which a lifeguard comes unasked.
const WEAK_SHARE: f64 = 0.4;
/// How far a crew flies off before it is gone, in metres.
const GONE_AFTER_M: f64 = 700.0;
/// How far a lifeguard has to be from every player to be gone, in metres.
const GUARD_GONE_M: f64 = 110.0;
/// How far off players are told of somebody stuck, in metres, and how long words of it
/// are shown, in seconds.
const TOLD_WITHIN_M: f64 = 400.0;
const TOLD_FOR_S: f64 = 8.0;
/// How far from every player somebody stuck is left behind, in metres.
const LEFT_BEHIND_M: f64 = 900.0;
/// How deep the sea stands over the ground where people who come out of it are on dry sand,
/// in metres: less than nothing.
const DRY_ENOUGH_M: f64 = -0.5;
/// How fast they walk there, in metres per second, for how long at most, in seconds, and how
/// far from every player those who were stuck are gone, in metres.
const WALKS_M_S: f64 = 1.2;
const WALKS_FOR_S: f64 = 90.0;
const OUT_OF_SIGHT_M: f64 = 120.0;
/// How near a player they are among the town's people again, in metres: nearer than the town
/// takes people in who have no place on its streets.
const KNOWN_WITHIN_M: f64 = 50.0;
/// The most calls that are answered at once.
const MOST_CALLS: usize = 4;
/// How far from where they asked a player on foot is away from it, in metres.
const AWAY_FROM_IT_M: f64 = 60.0;
/// How high the sun has to be for lifeguards, in radians.
const SUN_RAD: f64 = 0.05;

/// Where the crews of the world have their stations.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RescueStations {
    /// Fire stations, which fire engines and ambulances set out from.
    pub fire: Vec<Refuge>,
    /// Where rescue helicopters stand.
    pub air: Vec<Refuge>,
    /// Where rescue boats lie.
    pub boats: Vec<Refuge>,
}

/// A request for somebody near a player to get stuck, put in the server's world as a
/// resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetStuck {
    /// On a cliff.
    OnACliff,
    /// Far out in the water.
    AtSea,
    /// On the roof of a building.
    OnARoof,
    /// At a window high up in one.
    AtAWindow,
}

/// What has come of whoever was stuck, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FarRescueWatch {
    /// How many got stuck in this session.
    pub stuck: u32,
    /// How many crews set out.
    pub sent: u32,
    /// By which means the last did: 1 for a helicopter, 2 for a boat, 3 for a lifeguard,
    /// 4 for a crew with ropes and 5 for a fire engine with its ladder.
    pub last_kind: u32,
    /// How many of those who were stuck a crew brought to safety.
    pub by_crew: u32,
    /// How many a player did.
    pub by_player: u32,
    /// How many times a crew fetched a player.
    pub players_fetched: u32,
    /// Where whoever is stuck is.
    pub someone: Option<Geodetic>,
    /// Where the crew that is on its way or at work is.
    pub crew: Option<Geodetic>,
    /// Whether a player has hold of whoever is stuck, or has them aboard.
    pub is_held: bool,
}

/// A player whom a crew has with them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fetched {
    /// Where they were taken up.
    pub(super) from: Geodetic,
}

/// How somebody came to need a crew.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Plight {
    /// They can get neither up nor down a cliff.
    OnACliff,
    /// The sea carries them out.
    Adrift,
    /// Their aeroplane has gone under.
    OutOfAPlane,
    /// They have lost their way and hurt a foot.
    Lost,
    /// The door of a roof has fallen shut behind them.
    OnARoof,
    /// The door of their room is jammed, and they lean out of its window.
    AtAWindow,
}

impl Plight {
    fn is_sea(self) -> bool {
        matches!(self, Self::Adrift | Self::OutOfAPlane)
    }

    /// Whether they are up on a building, where nobody gets to them over the ground.
    fn is_high(self) -> bool {
        matches!(self, Self::OnARoof | Self::AtAWindow)
    }

    /// What players around are told, up to how far off it is.
    fn words(self) -> &'static str {
        match self {
            Self::OnACliff => "Someone is stuck on the cliff",
            Self::Adrift => "Someone is being carried out to sea",
            Self::OutOfAPlane => "The pilot is in the water",
            Self::Lost => "The lost hiker has called for a crew",
            Self::OnARoof => "Someone is locked out on a roof",
            Self::AtAWindow => "Someone cannot get out of their room and calls from the window",
        }
    }
}

/// Somebody of the town who is stuck, or was.
struct Stranded {
    entity: Entity,
    /// Which of the town's people they are.
    id: u64,
    place: Geodetic,
    heading_rad: f64,
    /// Where they got stuck.
    stuck_at: Geodetic,
    held: Option<helper::Hold>,
    plight: Plight,
}

/// Who needs to be fetched.
enum Who {
    Player(PeerId),
    Stranded(Stranded),
}

/// How far a call has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// No crew has set out.
    Rung,
    Coming,
    /// The line goes down to them.
    LineDown,
    /// They come up on it.
    LineUp,
    /// They are aboard or in tow.
    Carried,
    /// They go down on the line.
    PutDown,
}

/// A call for a crew.
struct Call {
    who: Who,
    is_sea: bool,
    /// Whether whoever is to be fetched asked for it. A lifeguard comes unasked as well.
    asked: bool,
    /// Where they were when it was made.
    at: Geodetic,
    /// How long ago that was, and how long after it a crew sets out, in seconds.
    since_s: f64,
    sets_out_s: f64,
    stage: Stage,
    /// How long that has gone on, in seconds.
    for_s: f64,
    crew: Option<Crew>,
    /// Where a ladder comes to, for whoever is high up on a building.
    high: Option<HighPlace>,
    /// Where they are brought, once that is known.
    to: Option<Geodetic>,
}

/// The calls there are, the crews that go back, and what has come of others.
pub(super) struct FarRescues {
    pub(super) rules: FarRescueRules,
    calls: Vec<Call>,
    leaving: Vec<Crew>,
    /// Those who were stuck and walk off, with how long they have.
    freed: Vec<(Stranded, f64)>,
    /// Those on their way up to the helicopter of a friend.
    hauls: Vec<friend::Haul>,
    /// Until which second of play no lifeguard comes to a player unasked.
    left_alone: Vec<(PeerId, f64)>,
    watch: FarRescueWatch,
}

impl FarRescues {
    pub(super) fn new(rules: FarRescueRules) -> Self {
        Self {
            rules,
            calls: Vec::new(),
            leaving: Vec::new(),
            freed: Vec::new(),
            hauls: Vec::new(),
            left_alone: Vec::new(),
            watch: FarRescueWatch::default(),
        }
    }

    /// The call a player made, or that was made for them.
    fn of_player(&self, peer: PeerId) -> Option<&Call> {
        self.calls
            .iter()
            .find(|call| matches!(call.who, Who::Player(of) if of == peer))
    }

    /// Whether a crew comes for a player or has them.
    pub(super) fn comes_for(&self, peer: PeerId) -> bool {
        self.of_player(peer).is_some()
    }
}

impl Call {
    /// Whether a crew has whoever it came for on its line, aboard or in tow.
    fn has_them(&self) -> bool {
        matches!(self.stage, Stage::LineUp | Stage::Carried | Stage::PutDown)
    }

    /// Whether whoever it is about leans out of a window.
    fn is_at_window(&self) -> bool {
        matches!(&self.who, Who::Stranded(someone) if someone.plight == Plight::AtAWindow)
    }

    fn goes_on_to(&mut self, stage: Stage) {
        self.stage = stage;
        self.for_s = 0.0;
    }
}

impl Player {
    /// Where they are, or were before a rescue crew took them up, or the street over them: what is kept of them, so
    /// that nobody comes back in the air under a helicopter.
    pub(super) fn stood_at(&self) -> Geodetic {
        let on_the_street = self.below().map_or(self.place, |below| below.over());
        self.fetched.map_or(on_the_street, |fetched| fetched.from)
    }
}

impl PlayServer {
    /// One tick of whoever is stuck and those who fetch them.
    pub(super) fn step_far_rescues(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let tick = context.clock.tick().0;
        let asked = context.world.remove_resource::<GetStuck>();
        if asked.is_some() || tick.is_multiple_of(EVERY_TICKS) {
            self.look_who_is_stuck(asked, dt, context);
        }
        // Each in turn, with the others where they can be asked of.
        for _ in 0..self.far.calls.len() {
            let call = self.far.calls.remove(0);
            if let Some(call) = self.go_on_far(call, dt, context) {
                self.far.calls.push(call);
            }
        }
        self.step_leaving(dt, context);
        self.step_freed(dt, context);
        self.step_hauls(dt, context);
        let calls = &self.far.calls;
        let stranded = calls.iter().find_map(|call| match &call.who {
            Who::Stranded(someone) => Some(someone),
            Who::Player(_) => None,
        });
        self.far.watch.someone = stranded.map(|someone| someone.place);
        self.far.watch.is_held = stranded.is_some_and(|someone| someone.held.is_some());
        self.far.watch.crew = calls
            .iter()
            .find_map(|call| call.crew.as_ref())
            .map(|crew| crew.place);
        context.world.insert_resource(self.far.watch);
    }

    /// Has somebody get stuck now and then, and a lifeguard come to a player in trouble.
    fn look_who_is_stuck(
        &mut self,
        asked: Option<GetStuck>,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.far.rules;
        let is_stranded = |call: &Call| matches!(call.who, Who::Stranded(_));
        if self.far.calls.len() >= MOST_CALLS {
            return;
        }
        if !self.far.calls.iter().any(is_stranded) {
            let tick = context.clock.tick().0;
            let mut rng = SeededRng::new(self.config.weather_seed ^ STUCK_SALT).fork(tick);
            let every_s = dt * EVERY_TICKS as f64;
            let slips = rng.chance(rules.chance(rules.cliff_calls_an_hour, every_s));
            let drifts = rng.chance(rules.chance(rules.adrift_calls_an_hour, every_s));
            let shut_out = rng.chance(rules.chance(rules.roof_calls_an_hour, every_s));
            let shut_in = rng.chance(rules.chance(rules.window_calls_an_hour, every_s));
            let near: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
            if let Some(near) = near.get(rng.index(near.len().max(1))).copied() {
                let high = match asked {
                    Some(GetStuck::OnARoof) => Some(Plight::OnARoof),
                    Some(GetStuck::AtAWindow) => Some(Plight::AtAWindow),
                    None if shut_out => Some(Plight::OnARoof),
                    None if shut_in => Some(Plight::AtAWindow),
                    _ => None,
                };
                if let Some(plight) = high {
                    self.gets_stuck_high(near, plight, &mut rng, context);
                } else if asked == Some(GetStuck::OnACliff) || (asked.is_none() && slips) {
                    if let Some(at) = self.cliff_near(near, &mut rng) {
                        self.gets_stuck(None, near, at, Plight::OnACliff, context);
                    }
                } else if (asked.is_some() || drifts)
                    && let Some((at, _)) = self.far_out_near(near, &mut rng)
                {
                    self.gets_stuck(None, near, at, Plight::Adrift, context);
                }
            }
        }
        let seconds = context.clock.simulated_seconds();
        self.far
            .left_alone
            .retain(|(_, until_s)| *until_s > seconds);
        let in_trouble: Vec<PeerId> = self
            .players
            .iter()
            .filter(|(peer, player)| {
                player.character.mode == Mode::Swimming
                    && player.hurt.is_none()
                    && (player.character.health < self.character_rules.health * WEAK_SHARE
                        || (player.character.stamina_s <= 0.0 && self.is_pulled_out(player)))
                    && !self.far.comes_for(**peer)
                    && !self.far.left_alone.iter().any(|(of, _)| of == *peer)
                    && self.guard_for(player.place, context).is_some()
            })
            .map(|(peer, _)| *peer)
            .collect();
        for peer in in_trouble {
            self.far.left_alone.push((peer, seconds + LEAVES_ALONE_S));
            self.call_crew(peer, false, context);
            self.tell_player(peer, "A lifeguard has seen you and is on the way.", context);
        }
    }

    /// Has somebody be stuck on a roof or at a window near a player, if there is one that a
    /// ladder gets to.
    fn gets_stuck_high(
        &mut self,
        near: Geodetic,
        plight: Plight,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) {
        let at_window = plight == Plight::AtAWindow;
        let Some(high) = self.high_near(near, at_window, rng, context) else {
            return;
        };
        self.gets_stuck(None, near, high.feet, plight, context);
        if let Some(call) = self.far.calls.last_mut() {
            call.high = Some(high);
            if let Who::Stranded(someone) = &mut call.who {
                someone.heading_rad = high.outward_rad;
            }
        }
    }

    /// Has somebody need a crew at a place: whoever has a number, or somebody.
    pub(super) fn gets_stuck(
        &mut self,
        who: Option<u64>,
        near: Geodetic,
        at: Geodetic,
        plight: Plight,
        context: &mut ServerContext<'_>,
    ) {
        let tick = context.clock.tick().0;
        let is_sea = plight.is_sea();
        let id = who.unwrap_or_else(|| {
            SeededRng::new(self.config.weather_seed ^ STUCK_SALT)
                .fork(tick)
                .next_u64()
        });
        let look = self.town.looks_of(id);
        // Facing the slope they hold on to.
        let heading_rad = self.uphill_rad(at);
        let (entity, _) =
            spawn_replicated(context.world, Self::person_transform(at, heading_rad), look);
        self.far.watch.stuck += 1;
        self.far.calls.push(Call {
            who: Who::Stranded(Stranded {
                entity,
                id,
                place: at,
                heading_rad,
                stuck_at: at,
                held: None,
                plight,
            }),
            is_sea,
            asked: true,
            at,
            since_s: 0.0,
            sets_out_s: self.far.rules.sets_out_after_s,
            stage: Stage::Rung,
            for_s: 0.0,
            crew: None,
            high: None,
            to: None,
        });
        let what = plight.words();
        self.tell_around(at, context, |player| {
            let to = direction_words(bearing_rad(player.place, at));
            format!("{what}, {:.0} m to the {to}.", apart(player.place, at).0)
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "someone is stuck {} {:.0} m from a player, at {:.6}, {:.6}",
                match plight {
                    Plight::OnARoof => "on a roof",
                    Plight::AtAWindow => "at a window",
                    _ if is_sea => "out at sea",
                    _ => "on a cliff",
                },
                apart(near, at).0,
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
    }

    /// The compass direction the ground climbs in, in radians.
    fn uphill_rad(&self, at: Geodetic) -> f64 {
        let over = |east: f64, north: f64| {
            let there = aside(at, east, north);
            self.ground
                .height_m(there.latitude_rad, there.longitude_rad)
                .unwrap_or(0.0)
        };
        let (east, north) = (
            over(3.0, 0.0) - over(-3.0, 0.0),
            over(0.0, 3.0) - over(0.0, -3.0),
        );
        east.atan2(north)
    }

    /// Where a player needs to be fetched from who is not hurt: the sea, true, or a cliff or a
    /// roof, false. Nothing where they can walk away.
    fn needs_fetching(&self, player: &Player) -> Option<bool> {
        if self.far.rules.enabled < 0.5
            || !player.world_known
            || player.is_carried()
            || player.riding.is_some()
            || player.driving.is_some()
            || player.air.is_some()
        {
            return None;
        }
        if player.character.mode == Mode::Swimming {
            let is_sea = self
                .ground
                .basin_at(player.place.latitude_rad, player.place.longitude_rad);
            return is_sea.is_none().then_some(true);
        }
        (self.is_on_cliff(player.place) || self.is_on_high_roof(player)).then_some(false)
    }

    /// The seventh line of the phone: a way out for whoever is stuck, or a crew for whoever
    /// is somewhere that only a crew gets to.
    pub(super) fn way_out_line(&self, player: &Player) -> &'static str {
        let is_theirs = |call: &Call| {
            matches!(call.who, Who::Player(of)
                if self.players.get(&of).is_some_and(|it| it.net_id == player.net_id))
        };
        if self.far.calls.iter().any(is_theirs) {
            "7 Call the rescue crew off"
        } else if self.needs_fetching(player).is_some() {
            "7 Call for a rescue crew"
        } else {
            "7 I am stuck"
        }
    }

    /// Acts on that line. Returns false when it is for whoever is only stuck.
    pub(super) fn call_for_rescue(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if let Some(call) = self.far.of_player(peer) {
            if !call.has_them() {
                self.call_off(peer, context);
                self.tell_player(peer, "They turn back.", context);
            }
            return true;
        }
        let needs = self
            .players
            .get(&peer)
            .and_then(|it| self.needs_fetching(it));
        if needs.is_none() {
            return false;
        }
        self.call_crew(peer, true, context);
        self.tell_player(
            peer,
            "\"Stay where you are. We are sending somebody.\"",
            context,
        );
        true
    }

    /// Has a crew be sent to a player.
    fn call_crew(&mut self, peer: PeerId, asked: bool, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.panel = super::town::Panel::Closed;
        let at = player.place;
        // Water over their heads, whether they still swim or not.
        let is_sea = self
            .sea_over_m(at)
            .is_some_and(|deep_m| deep_m > self.character_rules.stand_depth_m);
        let high = self.ladder_to(at, context);
        self.far.calls.push(Call {
            who: Who::Player(peer),
            is_sea,
            asked,
            at,
            since_s: 0.0,
            sets_out_s: if asked {
                self.far.rules.player_sets_out_after_s
            } else {
                0.0
            },
            stage: Stage::Rung,
            for_s: 0.0,
            crew: None,
            high,
            to: None,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a rescue crew is called for a player {}, at {:.6}, {:.6}",
                if is_sea { "in the sea" } else { "on land" },
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
    }

    /// Has a crew come for a player who is badly hurt where no ambulance can. Returns
    /// whether one does.
    pub(super) fn fetch_the_hurt(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        if self.far.rules.enabled < 0.5 {
            return false;
        }
        if !self.far.comes_for(peer) {
            self.call_crew(peer, true, context);
        }
        true
    }

    fn call_off(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let is_theirs = |call: &Call| matches!(call.who, Who::Player(of) if of == peer);
        if let Some(index) = self.far.calls.iter().position(is_theirs) {
            let call = self.far.calls.remove(index);
            self.end_far(call, context);
        }
    }

    /// Tells players near a place of what goes on there. Whoever sits in something with an
    /// empty tank has that to read first.
    pub(super) fn tell_around(
        &mut self,
        at: Geodetic,
        context: &ServerContext<'_>,
        words: impl Fn(&Player) -> String,
    ) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let hears: Vec<PeerId> = self
            .players
            .iter()
            .filter(|(_, player)| {
                apart(player.place, at).0 <= TOLD_WITHIN_M && self.fuel(player) != 0.0
            })
            .map(|(peer, _)| *peer)
            .collect();
        for peer in hears {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((words(player), until_s));
            }
        }
    }

    pub(super) fn tell_player(&mut self, peer: PeerId, words: &str, context: &ServerContext<'_>) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words.to_owned(), until_s));
        }
    }

    /// Lets the crew of a call go, and whoever they came for stay where they are.
    fn end_far(&mut self, call: Call, context: &mut ServerContext<'_>) {
        if let Some(mut crew) = call.crew {
            crew.takes_line_in(context.world);
            self.far.leaving.push(crew);
        }
        match call.who {
            Who::Player(peer) => {
                if let Some(player) = self.players.get_mut(&peer) {
                    player.fetched = None;
                }
            }
            Who::Stranded(mut someone) => {
                someone.lets_go(context.world);
                context.world.despawn(someone.entity);
            }
        }
    }

    /// Whether a player no longer needs the crew that comes for them.
    fn is_out_of_it(&self, call: &Call, player: &Player) -> bool {
        if player.hurt.is_some() {
            return false;
        }
        let is_aboard = player.driving.is_some() || player.along.is_some();
        if is_aboard || player.riding.is_some() || player.air.is_some() {
            return true;
        }
        if call.is_sea {
            player.character.mode == Mode::OnFoot
        } else {
            // Off a roof is out of it, and across it is not.
            apart(player.place, call.at).0 > AWAY_FROM_IT_M
                || (call.high.is_some() && !heights::is_level_with(player.place, call.at))
        }
    }

    /// Moves a call on by a tick. Returns it unless it is over.
    fn go_on_far(
        &mut self,
        mut call: Call,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Call> {
        call.since_s += dt;
        call.for_s += dt;
        let at = match &call.who {
            Who::Player(peer) => self.players.get(peer).map(|player| player.place),
            Who::Stranded(someone) => Some(someone.place),
        };
        let Some(at) = at else {
            self.end_far(call, context);
            return None;
        };
        // A player who did not wait is in a hospital already.
        let is_taken = matches!(&call.who, Who::Player(peer)
            if self.players.get(peer).is_some_and(|player| player.fetched.is_some()));
        if matches!(call.who, Who::Player(_)) && call.has_them() && !is_taken {
            self.end_far(call, context);
            return None;
        }
        if let Who::Player(peer) = &call.who
            && !call.has_them()
            && let Some(player) = self.players.get(peer)
            && self.is_out_of_it(&call, player)
        {
            self.end_far(call, context);
            return None;
        }
        if matches!(call.who, Who::Stranded(_)) {
            if self.is_out_of_sight(at, LEFT_BEHIND_M) {
                self.end_far(call, context);
                return None;
            }
            call = self.is_helped(call, dt, context)?;
        }
        let is_held = matches!(&call.who, Who::Stranded(someone) if someone.held.is_some());
        if !is_held {
            call = self.crew_goes_on(call, at, dt, context)?;
        }
        if let Who::Stranded(someone) = &mut call.who
            && call.is_sea
            && someone.held.is_none()
            && matches!(call.stage, Stage::Rung | Stage::Coming)
        {
            // They go where the water does, and whoever fetches them looks for them there.
            let runs = self.sea_runs_m_s(someone.place) * dt;
            someone.place = aside(someone.place, runs.x, -runs.z);
        }
        self.show_stranded(&mut call, context);
        Some(call)
    }

    /// Moves the crew of a call on by a tick, given where whoever they came for is.
    /// Returns the call unless it is over.
    fn crew_goes_on(
        &mut self,
        mut call: Call,
        at: Geodetic,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Call> {
        let rules = self.far.rules;
        let Some(mut crew) = call.crew.take() else {
            if call.since_s >= rules.holds_out_s {
                self.gets_away(call, context);
                return None;
            }
            if let Some(crew) = self.ladder_still_up(&call, at) {
                call.crew = Some(crew);
                call.goes_on_to(Stage::LineDown);
                if let Who::Player(peer) = &call.who {
                    self.tell_player(*peer, "They are coming up for you now.", context);
                }
                return Some(call);
            }
            // One ladder has room there, and whoever called first comes down first.
            if self.ladder_is_taken_there(&call, at) {
                call.since_s = call.since_s.min(call.sets_out_s);
                return Some(call);
            }
            let looks = context.clock.tick().0.is_multiple_of(EVERY_TICKS / 2);
            if call.since_s >= call.sets_out_s && looks {
                call.crew = self.send_crew(&mut call, at, context);
            }
            return Some(call);
        };
        let left_m = match (crew.kind, call.stage) {
            (Kind::Helicopter, Stage::LineDown | Stage::LineUp | Stage::Coming) => {
                let over = match call.stage {
                    Stage::LineUp => crew.place,
                    _ => at,
                };
                let height_m = match call.stage {
                    Stage::LineUp => crew.place.height_m,
                    _ => self.flies_at_m(&crew, at),
                };
                crew.goes(over, height_m, rules.flies_m_s, dt)
            }
            (Kind::Helicopter, _) => {
                let to = call.to.unwrap_or(crew.from);
                let height_m = self.flies_at_m(&crew, to);
                crew.goes(to, height_m, rules.flies_m_s, dt)
            }
            (Kind::Boat, stage) => {
                let to = match stage {
                    Stage::Carried => call.to.unwrap_or(crew.from),
                    _ => at,
                };
                let height_m = self.sea_surface_m(crew.place, context);
                crew.goes(to, height_m, rules.boat_m_s, dt)
            }
            (Kind::Ropes, _) => return self.ropes_go_on(call, crew, at, dt, context),
            (Kind::Ladder, _) => return self.ladder_goes_on(call, crew, at, dt, context),
            (Kind::Guard, stage) => {
                let to = match stage {
                    Stage::Carried => call.to.unwrap_or(crew.from),
                    _ => at,
                };
                let speed_m_s = self.guard_speed_m_s(crew.place, stage == Stage::Carried);
                let stands_off_m = if stage == Stage::Carried {
                    0.0
                } else {
                    GRABS_M * 0.8
                };
                let left_m = apart(crew.place, to).0;
                if left_m > stands_off_m {
                    crew.walks(to, speed_m_s, dt);
                }
                left_m
            }
        };
        if crew.kind == Kind::Guard {
            let swims = self.stands_or_swims(&mut crew.place, context);
            pose(
                crew.entity,
                if swims {
                    StandIn::Swimming
                } else {
                    StandIn::Person
                },
                context.world,
            );
        }
        let is_still = left_m < STILL_WITHIN_M && crew.speed_m_s() < STILL_M_S;
        let winds = matches!(call.stage, Stage::LineDown | Stage::LineUp | Stage::PutDown);
        if winds && crew.line.is_some() && winches_sound(context.clock) {
            self.noise.make(NoiseKind::Winch, crew.place.to_ecef(), 0.0);
        }
        match (call.stage, crew.kind) {
            (Stage::Coming, _) if call.for_s > COMES_WITHIN_S => {
                call.crew = Some(crew);
                self.end_far_with(call, "They could not get through to you.", context);
                return None;
            }
            (Stage::Coming, Kind::Helicopter) => {
                let level_m = (crew.place.height_m - self.hovers_at_m(at)).abs();
                if is_still && level_m < LEVEL_WITHIN_M {
                    self.lets_line_down(&mut crew, ABOARD_AT_M, context.world);
                    call.goes_on_to(Stage::LineDown);
                }
            }
            (Stage::LineDown, _) => {
                let reach_m = crew.hook().height_m - at.height_m - HELD_UP_M;
                let line_m = crew.line.as_mut().map_or(0.0, |line| {
                    line.out_m = (line.out_m + rules.winch_m_s * dt).min(reach_m.max(ABOARD_AT_M));
                    line.out_m
                });
                if line_m >= reach_m - 0.1 && left_m < STILL_WITHIN_M {
                    self.is_taken_up(&call, at, context);
                    call.goes_on_to(Stage::LineUp);
                }
            }
            (Stage::LineUp, _) => {
                let line_m = crew.line.as_mut().map_or(0.0, |line| {
                    line.out_m = (line.out_m - rules.winch_m_s * dt).max(ABOARD_AT_M);
                    line.out_m
                });
                if line_m <= ABOARD_AT_M {
                    crew.takes_line_in(context.world);
                    let is_hurt = matches!(&call.who, Who::Player(peer) if self.is_hurt(*peer));
                    let hospital = nearest(self.config.hospitals.iter(), call.at)
                        .filter(|_| is_hurt)
                        .map(|hospital| hospital.place);
                    call.to = hospital.or_else(|| self.level_ground_near(call.at));
                    call.goes_on_to(Stage::Carried);
                } else {
                    let feet = raised(crew.hook(), -line_m - HELD_UP_M);
                    self.carry(&mut call, feet, dt);
                }
            }
            (Stage::Coming, Kind::Boat | Kind::Guard) => {
                let near_m = match crew.kind {
                    Kind::Boat => ALONGSIDE_M,
                    _ => GRABS_M,
                };
                if left_m < near_m && crew.speed_m_s() < ALONGSIDE_M_S {
                    if !call.asked && call.for_s > 0.0 {
                        // Beside whoever did not ask, until they say so.
                        call.sets_out_s += dt;
                        if call.sets_out_s > WAITS_BESIDE_S {
                            call.crew = Some(crew);
                            self.end_far(call, context);
                            return None;
                        }
                    } else {
                        self.is_taken_up(&call, at, context);
                        let shore = self.shore_near(at);
                        call.at = at;
                        call.to = shore.map(|shore| match crew.kind {
                            Kind::Boat => shore.shallow,
                            _ => shore.dry,
                        });
                        call.goes_on_to(Stage::Carried);
                    }
                }
            }
            // They have gone on already.
            (Stage::Coming, Kind::Ropes | Kind::Ladder) => {}
            (Stage::Carried, kind) => {
                let is_hurt = matches!(&call.who, Who::Player(peer) if self.is_hurt(*peer));
                let is_long = call.for_s > COMES_WITHIN_S || call.to.is_none();
                if call.for_s > TO_HOSPITAL_S && (is_hurt || is_long) {
                    call.crew = Some(crew);
                    self.is_flown_off(call, context);
                    return None;
                }
                match kind {
                    Kind::Ropes | Kind::Ladder => {}
                    Kind::Helicopter => {
                        let to = call.to.unwrap_or(at);
                        self.carry(&mut call, raised(crew.place, -1.0), dt);
                        let level_m = (crew.place.height_m - self.hovers_at_m(to)).abs();
                        if is_still && level_m < LEVEL_WITHIN_M && !is_hurt {
                            self.lets_line_down(&mut crew, ABOARD_AT_M, context.world);
                            call.goes_on_to(Stage::PutDown);
                        }
                    }
                    Kind::Boat => {
                        self.carry(&mut call, crew.place, dt);
                        if left_m < ALONGSIDE_M && !is_hurt {
                            let to = call.to.unwrap_or(crew.place);
                            let mut feet = self.wades_from(crew.place, bearing_rad(call.at, to));
                            self.stands_or_swims(&mut feet, context);
                            self.carry(&mut call, feet, dt);
                            call.crew = Some(crew);
                            self.is_safe(call, context);
                            return None;
                        }
                    }
                    Kind::Guard => {
                        let (sin, cos) = crew.heading_rad.sin_cos();
                        let mut behind =
                            aside(crew.place, -sin * TOWED_BEHIND_M, -cos * TOWED_BEHIND_M);
                        self.stands_or_swims(&mut behind, context);
                        self.carry(&mut call, behind, dt);
                        if left_m < 0.5 && !is_hurt {
                            call.crew = Some(crew);
                            self.is_safe(call, context);
                            return None;
                        }
                    }
                }
            }
            (Stage::PutDown, _) => {
                let ground_m = self
                    .ground
                    .height_m(crew.place.latitude_rad, crew.place.longitude_rad)
                    .unwrap_or(at.height_m);
                let reach_m = crew.hook().height_m - ground_m - HELD_UP_M;
                let line_m = crew.line.as_mut().map_or(reach_m, |line| {
                    line.out_m = (line.out_m + rules.winch_m_s * dt).min(reach_m);
                    line.out_m
                });
                self.carry(&mut call, raised(crew.hook(), -line_m - HELD_UP_M), dt);
                if line_m >= reach_m - 0.02 {
                    call.crew = Some(crew);
                    self.is_safe(call, context);
                    return None;
                }
            }
            (Stage::Rung, _) => call.goes_on_to(Stage::Coming),
        }
        self.show_crew(&crew, context.world);
        call.crew = Some(crew);
        self.show_fetched(&call, context);
        Some(call)
    }

    /// How high a helicopter flies on its way to somewhere, in metres above the ellipsoid.
    fn flies_at_m(&self, crew: &Crew, to: Geodetic) -> f64 {
        let hovers_m = self.hovers_at_m(to);
        let left_m = apart(crew.place, to).0;
        if left_m < STILL_WITHIN_M * 4.0 {
            return hovers_m;
        }
        let height_m = |at: Geodetic| self.ground.height_m(at.latitude_rad, at.longitude_rad);
        let ground_m = height_m(crew.place)
            .unwrap_or(0.0)
            .max(self.config.ocean.level_m())
            .max(to.height_m);
        let share = (left_m / COMES_DOWN_WITHIN_M).min(1.0);
        hovers_m.max(hovers_m + (ground_m + CRUISES_M - hovers_m) * share)
    }

    /// How high the sea is at a place now, in metres above the ellipsoid.
    fn sea_surface_m(&self, at: Geodetic, context: &ServerContext<'_>) -> f64 {
        let deep_m = self.sea_over_m(at).unwrap_or(20.0).max(0.0);
        let (east, north) = sea_map(at);
        let seconds = context.clock.simulated_seconds();
        self.config
            .ocean
            .height_over_m(east, north, seconds, deep_m)
    }

    /// Puts a place at the height of the feet of somebody there, on the ground or afloat.
    /// Returns whether they swim.
    fn stands_or_swims(&self, at: &mut Geodetic, context: &ServerContext<'_>) -> bool {
        let Some(floor_m) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
            return false;
        };
        let swims = self.config.ocean.level_m() - floor_m > SWIMS_FROM_M;
        at.height_m = if swims {
            let under_m = f64::from(self.person_size().y) * super::rescue::SHARE_UNDER;
            (self.sea_surface_m(*at, context) - under_m).max(floor_m)
        } else {
            floor_m
        };
        swims
    }

    fn guard_speed_m_s(&self, at: Geodetic, tows: bool) -> f64 {
        let rules = &self.rescues.rules;
        match self.sea_over_m(at) {
            Some(deep_m) if deep_m > SWIMS_FROM_M => {
                if tows {
                    rules.tows_m_s
                } else {
                    rules.swims_m_s
                }
            }
            Some(deep_m) if deep_m > 0.2 => rules.wades_m_s,
            _ if tows => rules.wades_m_s,
            _ => rules.runs_m_s,
        }
        .max(0.1)
    }

    /// The post of a lifeguard who can swim out to a place by day: where it is.
    fn guard_for(&self, at: Geodetic, context: &ServerContext<'_>) -> Option<Geodetic> {
        let now = self.world_time(context.clock.simulated_seconds());
        let within_m = self.rescues.rules.post_within_m;
        let is_day = ow_sky::sun_elevation_rad(now, self.config.start) > SUN_RAD;
        if !is_day || self.rescues.rules.enabled < 0.5 {
            return None;
        }
        let post = self
            .config
            .lifeguard_posts
            .iter()
            .map(|post| (apart(post.place, at).0, post.place))
            .filter(|(away_m, _)| *away_m <= within_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let shore = self.shore_near(at)?;
        (shore.away_m <= self.far.rules.guard_swims_m).then_some(post)
    }

    /// Sends a crew to whoever a call is about. Nothing while none can come.
    fn send_crew(
        &mut self,
        call: &mut Call,
        at: Geodetic,
        context: &mut ServerContext<'_>,
    ) -> Option<Crew> {
        let is_player = matches!(call.who, Who::Player(_));
        let guard = (call.is_sea && is_player)
            .then(|| self.guard_for(at, context))
            .flatten();
        let has_shore = |shore: Option<Shore>| shore.is_some();
        let boats = nearest(self.config.stations.boats.iter(), at).cloned();
        let boat = (call.is_sea && guard.is_none() && has_shore(self.shore_near(at)))
            .then(|| {
                let from_rad = boats.as_ref().map_or(std::f64::consts::PI, |station| {
                    bearing_rad(at, station.place)
                });
                self.boat_comes_from(at, from_rad)
            })
            .flatten();
        if let Some(high) = call.high {
            let crew = self.send_ladder(high, context)?;
            let station = self.traffic.station_for(at);
            let words = station.map_or_else(
                || "A fire engine with a ladder is on its way.".to_owned(),
                |(name, _)| format!("A fire engine with a ladder is on its way from {name}."),
            );
            self.has_set_out(call, &crew, (at, &words), context);
            return Some(crew);
        }
        let ropes = (!call.is_sea).then(|| self.ropes_for(call, at)).flatten();
        let (kind, from, station) = if let Some((_, from)) = ropes {
            (Kind::Ropes, from, None)
        } else if let Some(mut post) = guard {
            post.height_m = self
                .ground
                .height_m(post.latitude_rad, post.longitude_rad)?;
            (Kind::Guard, post, None)
        } else if let Some(mut from) = boat {
            from.height_m = self.config.ocean.level_m();
            (Kind::Boat, from, boats)
        } else {
            let station = nearest(self.config.stations.air.iter(), at).cloned();
            let from_rad = station
                .as_ref()
                .map_or(0.3, |station| bearing_rad(at, station.place));
            let (sin, cos) = from_rad.sin_cos();
            let far_m = self.far.rules.flies_from_m;
            let from = raised(aside(at, sin * far_m, cos * far_m), CRUISES_M * 1.5);
            (Kind::Helicopter, from, station)
        };
        if kind == Kind::Guard {
            self.noise.make(NoiseKind::Whistle, from.to_ecef(), 0.0);
        }
        let mut crew = self.crew_appears(kind, from, bearing_rad(from, at), context);
        crew.edge = ropes.map(|(edge, _)| edge);
        let what = match kind {
            Kind::Helicopter => "A rescue helicopter is on its way",
            Kind::Boat => "A rescue boat is on its way",
            Kind::Guard => "A lifeguard is on the way",
            Kind::Ropes => "A rope crew is on its way",
            Kind::Ladder => "A fire engine is on its way",
        };
        let words = station.map_or_else(
            || format!("{what}."),
            |station| format!("{what} from {}.", station.name),
        );
        self.has_set_out(call, &crew, (at, &words), context);
        Some(crew)
    }

    /// Notes that a crew has set out to a place, and tells whoever is around.
    fn has_set_out(
        &mut self,
        call: &mut Call,
        crew: &Crew,
        (at, words): (Geodetic, &str),
        context: &mut ServerContext<'_>,
    ) {
        call.goes_on_to(Stage::Coming);
        self.far.watch.sent += 1;
        self.far.watch.last_kind = match crew.kind {
            Kind::Helicopter => 1,
            Kind::Boat => 2,
            Kind::Guard => 3,
            Kind::Ropes => 4,
            Kind::Ladder => 5,
        };
        if call.asked {
            self.tell_around(at, context, |_| words.to_owned());
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "{} {:.0} m away",
                words.trim_end_matches('.'),
                apart(crew.place, at).0
            ),
        );
    }

    /// Has a crew take hold of whoever they came for.
    fn is_taken_up(&mut self, call: &Call, at: Geodetic, context: &mut ServerContext<'_>) {
        if let Who::Player(peer) = &call.who {
            let peer = *peer;
            self.let_go_of(peer, context);
            if let Some(player) = self.players.get_mut(&peer) {
                player.fetched = Some(Fetched { from: at });
                player.panel = super::town::Panel::Closed;
            }
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a rescue crew has them after {:.0} s", call.since_s),
        );
    }

    /// Has whoever is fetched be at a place, their feet there.
    fn carry(&mut self, call: &mut Call, feet: Geodetic, dt: f64) {
        match &mut call.who {
            Who::Stranded(someone) => someone.place = feet,
            Who::Player(peer) => self.is_carried_to(*peer, feet, dt),
        }
    }

    /// Has a player whom somebody has on a line or aboard be at a place, their feet there.
    fn is_carried_to(&mut self, peer: PeerId, feet: Geodetic, dt: f64) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let (over_m, up_m) = apart(player.place, feet);
        player.speed_m_s = (over_m / dt.max(1e-6)) as f32;
        player.climb_m_s = (up_m / dt.max(1e-6)) as f32;
        player.above_m = 0.0;
        player.sprinting = false;
        player.place = feet;
        player.character.position = DVec3::new(0.0, feet.height_m, 0.0);
        player.character.velocity = DVec3::ZERO;
    }

    /// Shows a player whom a crew has: on the line, in tow or in the boat, and not at all
    /// inside a helicopter.
    fn show_fetched(&self, call: &Call, context: &mut ServerContext<'_>) {
        let (Who::Player(peer), Some(crew), true) = (&call.who, &call.crew, call.has_them()) else {
            return;
        };
        let Some(player) = self.players.get(peer) else {
            return;
        };
        let seconds = context.clock.simulated_seconds();
        let facing_rad = crew.heading_rad;
        let (kind, at) = match (crew.kind, call.stage) {
            (Kind::Helicopter, Stage::Carried) => (None, None),
            (Kind::Boat, _) => (Some(StandIn::Sitting), crew.seated(context.world)),
            (Kind::Guard, _) => (
                Some(StandIn::Floating),
                Some(Self::person_transform(
                    player.place,
                    facing_rad + std::f64::consts::PI,
                )),
            ),
            (kind, _) => (
                Some(if kind == Kind::Ladder {
                    StandIn::OnLadder
                } else {
                    StandIn::Person
                }),
                Some(Self::person_transform(player.place, facing_rad)),
            ),
        };
        let mut look = self.dressed(self.color_of(player, seconds));
        if let (Appearance::Figure { kind: posed, .. }, Some(kind)) = (&mut look, kind) {
            *posed = kind;
        }
        let look = if kind.is_some() {
            look
        } else {
            Appearance::Hidden
        };
        if let (Some(at), Some(transform)) = (at, context.world.get_mut::<Transform>(player.entity))
        {
            *transform = at;
        }
        if let Some(shown) = context.world.get_mut::<Appearance>(player.entity)
            && *shown != look
        {
            *shown = look;
        }
    }

    /// Shows whoever is stuck: holding on, waving from the water, on a line, or aboard.
    fn show_stranded(&mut self, call: &mut Call, context: &mut ServerContext<'_>) {
        let has_them = call.has_them();
        let (crew, stage) = (call.crew.as_ref(), call.stage);
        // Nobody shouts at a helicopter that hangs over them.
        let crew_is_far = crew.is_none_or(|_| stage == Stage::Coming);
        let Who::Stranded(someone) = &mut call.who else {
            return;
        };
        let mut look = self.town.looks_of(someone.id);
        let (mut at, mut kind) = (None, Some(StandIn::Person));
        if has_them {
            match crew.map(|crew| crew.kind) {
                Some(Kind::Helicopter) if stage == Stage::Carried => kind = None,
                Some(Kind::Ladder) => kind = Some(StandIn::OnLadder),
                Some(Kind::Boat) => {
                    kind = Some(StandIn::Sitting);
                    at = crew.and_then(|crew| crew.seated(context.world));
                }
                _ => {}
            }
        } else if let Some(hold) = &someone.held {
            (kind, at) = self.shown_with(hold, someone, context);
        } else if someone.plight.is_high() {
            // They wave with both arms.
            let beat = (context.clock.tick().0 + someone.id % CALLS_EVERY_TICKS) / WAVES_TICKS;
            let waves = crew_is_far && beat.is_multiple_of(2);
            kind = Some(if waves {
                StandIn::Directing
            } else {
                StandIn::Person
            });
        } else {
            let swims = self.stands_or_swims(&mut someone.place, context);
            kind = Some(if swims {
                StandIn::Struggling
            } else if someone.plight == Plight::Lost {
                StandIn::Sitting
            } else {
                StandIn::Climbing
            });
        }
        let calls =
            matches!(kind, Some(StandIn::Climbing | StandIn::Sitting)) || someone.plight.is_high();
        if calls && !has_them && someone.held.is_none() && crew_is_far {
            let turn = context.clock.tick().0 + someone.id % CALLS_EVERY_TICKS;
            if turn.is_multiple_of(CALLS_EVERY_TICKS) {
                self.noise
                    .make(NoiseKind::Help, someone.place.to_ecef(), 0.0);
            }
        }
        if let (Appearance::Figure { kind: posed, .. }, Some(kind)) = (&mut look, kind) {
            *posed = kind;
        }
        let look = if kind.is_some() {
            look
        } else {
            Appearance::Hidden
        };
        let at = at.unwrap_or_else(|| Self::person_transform(someone.place, someone.heading_rad));
        if let Some(transform) = context.world.get_mut::<Transform>(someone.entity) {
            *transform = at;
        }
        if let Some(shown) = context.world.get_mut::<Appearance>(someone.entity)
            && *shown != look
        {
            *shown = look;
        }
    }

    /// Lets whoever a crew brought to safety go there.
    fn is_safe(&mut self, mut call: Call, context: &mut ServerContext<'_>) {
        if let Some(mut crew) = call.crew.take() {
            crew.takes_line_in(context.world);
            self.far.leaving.push(crew);
        }
        let took_s = call.since_s;
        match call.who {
            Who::Player(peer) => {
                self.far.watch.players_fetched += 1;
                let rules = self.character_rules;
                if let Some(player) = self.players.get_mut(&peer) {
                    player.fetched = None;
                    let health = player.character.health;
                    let facing_rad = player.character.facing_rad;
                    player.character = Character::new(DVec3::ZERO, facing_rad, &rules);
                    player.character.health = health;
                    player.speed_m_s = 0.0;
                    player.climb_m_s = 0.0;
                }
                self.tell_player(peer, "\"There you go. Look after yourself.\"", context);
            }
            Who::Stranded(someone) => {
                self.far.watch.by_crew += 1;
                self.tell_near(
                    someone.place,
                    "The crew has brought them to safety.",
                    context,
                );
                self.far.freed.push((someone, 0.0));
            }
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a rescue crew brought them to safety after {took_s:.0} s"),
        );
    }

    /// Has a crew that found nowhere to put somebody down, or has somebody badly hurt, take
    /// them right away: a player to a hospital.
    fn is_flown_off(&mut self, call: Call, context: &mut ServerContext<'_>) {
        if let Who::Player(peer) = &call.who {
            let peer = *peer;
            self.far.watch.players_fetched += 1;
            if let Some(player) = self.players.get_mut(&peer) {
                player.fetched = None;
            }
            if self.is_hurt(peer) {
                self.wakes_in_hospital(peer, context);
            } else {
                let hospital = nearest(self.config.hospitals.iter(), call.at).cloned();
                let (to, heading_rad) = hospital
                    .map_or((self.config.start, self.config.heading_rad), |hospital| {
                        (hospital.place, hospital.heading_rad)
                    });
                if let Some(player) = self.players.get_mut(&peer) {
                    player.deck_m = None;
                    player.aloft_m = None;
                }
                self.put_at(peer, to, heading_rad);
            }
        } else {
            self.far.watch.by_crew += 1;
        }
        self.end_far(call, context);
    }

    /// Ends a call that came to nothing, and tells a player so.
    fn end_far_with(&mut self, call: Call, words: &str, context: &mut ServerContext<'_>) {
        if let Who::Player(peer) = &call.who {
            self.tell_player(*peer, words, context);
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a rescue crew did not get through");
        self.gets_away(call, context);
    }

    /// Has whoever nobody could come for get away by themselves.
    fn gets_away(&mut self, call: Call, context: &mut ServerContext<'_>) {
        if let Who::Stranded(someone) = &call.who {
            let at = someone.place;
            self.tell_near(at, "They have got away by themselves.", context);
        }
        self.end_far(call, context);
    }

    /// One tick of the crews on their way back.
    fn step_leaving(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.far.rules;
        for mut crew in std::mem::take(&mut self.far.leaving) {
            if crew.kind == Kind::Ladder {
                let crew = self.ladder_goes_home(crew, dt, context);
                self.far.leaving.extend(crew);
                continue;
            }
            let to = crew.from;
            let (left_m, gone_m) = match crew.kind {
                Kind::Helicopter => {
                    let height_m = self.flies_at_m(&crew, to).max(to.height_m);
                    let left_m = crew.goes(to, height_m, rules.flies_m_s, dt);
                    (left_m, GONE_AFTER_M)
                }
                Kind::Boat => {
                    let height_m = self.sea_surface_m(crew.place, context);
                    let left_m = crew.goes(to, height_m, rules.boat_m_s, dt);
                    (left_m, GONE_AFTER_M)
                }
                Kind::Ropes => self.ropes_go_home(&mut crew, dt, context),
                Kind::Ladder => (0.0, 0.0),
                Kind::Guard => {
                    let speed_m_s = self.guard_speed_m_s(crew.place, false).min(2.6);
                    let left_m = crew.walks(to, speed_m_s, dt);
                    let swims = self.stands_or_swims(&mut crew.place, context);
                    pose(
                        crew.entity,
                        if swims {
                            StandIn::Swimming
                        } else {
                            StandIn::Person
                        },
                        context.world,
                    );
                    (left_m, GUARD_GONE_M)
                }
            };
            if left_m < 6.0 || self.is_out_of_sight(crew.place, gone_m) {
                crew.goes_away(context.world);
                continue;
            }
            self.show_crew(&crew, context.world);
            self.far.leaving.push(crew);
        }
    }

    /// One tick of those who were stuck and walk off. Near a player they are among the town's
    /// people again as soon as they are on dry land, and do as everyone does there.
    fn step_freed(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        for (mut someone, mut walked_s) in std::mem::take(&mut self.far.freed) {
            walked_s += dt;
            let is_gone = walked_s > WALKS_FOR_S
                || (walked_s > 10.0 && self.is_out_of_sight(someone.place, OUT_OF_SIGHT_M));
            if is_gone {
                context.world.despawn(someone.entity);
                continue;
            }
            let deep_m = self.sea_over_m(someone.place).unwrap_or(-1.0);
            if deep_m <= DRY_ENOUGH_M && !self.is_out_of_sight(someone.place, KNOWN_WITHIN_M) {
                context.world.despawn(someone.entity);
                let heading_rad = someone.heading_rad;
                let world = &mut *context.world;
                self.town
                    .goes_on(someone.id, someone.place, heading_rad, world);
                continue;
            }
            // Out of the water first, and then along on level ground.
            if deep_m > DRY_ENOUGH_M {
                someone.heading_rad = self.uphill_rad(someone.place);
            }
            if walked_s > 4.0 || deep_m > 0.0 {
                let (sin, cos) = someone.heading_rad.sin_cos();
                let step_m = WALKS_M_S * dt;
                let ahead = aside(someone.place, sin * 2.0, cos * 2.0);
                let is_easy = self.slope_rad(ahead).is_some_and(|slope| slope < 0.35)
                    && self.is_clear_ahead(someone.place, ahead, context);
                if is_easy {
                    someone.place = aside(someone.place, sin * step_m, cos * step_m);
                } else {
                    someone.heading_rad += dt * 0.8;
                }
            }
            let swims = self.stands_or_swims(&mut someone.place, context);
            if let Some(transform) = context.world.get_mut::<Transform>(someone.entity) {
                *transform = Self::person_transform(someone.place, someone.heading_rad);
            }
            pose(
                someone.entity,
                if swims {
                    StandIn::Swimming
                } else {
                    StandIn::Person
                },
                context.world,
            );
            self.far.freed.push((someone, walked_s));
        }
    }

    /// Whether nothing stands between two places at the height of somebody's chest.
    fn is_clear_ahead(&self, from: Geodetic, to: Geodetic, context: &ServerContext<'_>) -> bool {
        let from = raised(from, 1.0).to_ecef();
        let way = raised(to, 1.0).to_ecef() - from;
        let far_m = way.length().max(1e-6);
        let hit = context
            .ports
            .physics
            .raycast(from, (way / far_m).as_vec3(), far_m, None);
        hit.is_none()
    }

    /// What a player whom a crew has or comes to is told, or who is beside somebody stuck.
    pub(super) fn far_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        if let Some(call) = self.far.of_player(peer) {
            let crew = call.crew.as_ref()?;
            let away_m = apart(crew.place, player.place).0;
            return Some(match (call.stage, crew.kind) {
                (Stage::Coming, _) if !call.asked && away_m < GRABS_M * 1.5 => {
                    "Press E to have the lifeguard bring you in".to_owned()
                }
                (Stage::Coming, _) if !call.asked => return None,
                (Stage::Coming, Kind::Helicopter) => {
                    format!("The helicopter is {away_m:.0} m away. Stay where you are")
                }
                (Stage::Coming, Kind::Boat) => format!("The rescue boat is {away_m:.0} m away"),
                (Stage::Coming, Kind::Guard) => format!("The lifeguard is {away_m:.0} m away"),
                (Stage::Coming, Kind::Ropes) => {
                    format!("The rope crew is {away_m:.0} m away, over you. Stay where you are")
                }
                (Stage::Coming, Kind::Ladder) => {
                    format!("The fire engine is {away_m:.0} m away. Stay where you are")
                }
                (Stage::LineDown, Kind::Ladder) => {
                    "Stay where you are. They bring the ladder up to you".to_owned()
                }
                (Stage::LineUp, Kind::Ladder) => {
                    "Hold on. You are on the way down the ladder".to_owned()
                }
                (Stage::LineDown, Kind::Ropes) => {
                    "Stay where you are. One of them climbs down to you".to_owned()
                }
                (Stage::LineUp, Kind::Ropes) => "Hold on. You are on the rope, going up".to_owned(),
                (Stage::LineDown, _) => "Stay where you are. The line comes down".to_owned(),
                (Stage::LineUp, _) => "Hold on. You are on the line".to_owned(),
                (Stage::Carried, Kind::Guard) => "The lifeguard has you".to_owned(),
                (Stage::Carried, _) => "You are safe aboard".to_owned(),
                (Stage::PutDown, _) => "Nearly down".to_owned(),
                (Stage::Rung, _) => return None,
            });
        }
        self.stranded_prompt(peer, player)
    }

    /// The use key where a crew or somebody stuck is. Returns whether it was for that.
    pub(super) fn use_far(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        if self.use_friend_line(peer, context) {
            return true;
        }
        let is_theirs = |call: &&mut Call| matches!(call.who, Who::Player(of) if of == peer);
        if let Some(call) = self.far.calls.iter_mut().find(is_theirs) {
            if call.has_them() {
                return true;
            }
            let is_beside = call
                .crew
                .as_ref()
                .zip(self.players.get(&peer))
                .is_some_and(|(crew, player)| apart(crew.place, player.place).0 < GRABS_M * 1.5);
            if !call.asked && is_beside {
                call.asked = true;
                return true;
            }
        }
        self.use_stranded(peer, context)
    }
}

/// Has a figure take a pose.
fn pose(entity: Entity, pose: StandIn, world: &mut World) {
    if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(entity)
        && *kind != pose
    {
        *kind = pose;
    }
}
