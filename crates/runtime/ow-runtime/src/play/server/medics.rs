//! People taken ill in the street, and the ambulance that comes for them.
//!
//! Now and then someone near a player goes down and stays down. An ambulance
//! sets out from out of sight, hurries there with its siren on while drivers
//! pull over, and stops beside them. Its crew of two looks after them until
//! they are on their feet again, and drives off. A player who gives first aid
//! first saves the crew most of its work. Nobody dies of any of it. Round somebody who lies in
//! the street the crew puts up tape meanwhile.
//!
//! The same ambulances come for whoever a vehicle has hit hard, and for a player who has
//! no health left: see [`super::hurt`]. A few calls can go on at once.

use super::PlayServer;
use super::offered::{LYING_M, Sight};
use super::town::{apart, on_foot};
use super::traffic::{BESIDE_ROAD_M, Service};
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_traffic::EmergencyRules;

/// What the crew wears.
const CREW_COLOR: [f32; 4] = [0.05, 0.09, 0.2, 1.0];
/// How fast the crew goes to someone, and back, in metres per second.
pub(super) const CREW_RUNS_M_S: f64 = 3.2;
pub(super) const CREW_WALKS_M_S: f64 = 1.5;
/// How near their place one of them is when they are there, in metres.
const THERE_M: f64 = 0.15;
/// How far from the middle of someone lying they kneel, in metres.
const KNEELS_BESIDE_M: f64 = 0.75;
/// The same for whoever sits hurt in a car.
const KNEELS_BESIDE_CAR_M: f64 = 1.7;
/// How far behind their ambulance and how far apart they get out, in metres.
const GETS_OUT_BEHIND_M: f64 = 0.7;
const GETS_OUT_APART_M: f64 = 0.6;
/// How near someone lying a player gives them first aid, in metres.
const AID_WITHIN_M: f64 = 2.0;
/// How far off players are told of it, in metres, and how long, in seconds.
const TOLD_WITHIN_M: f64 = 120.0;
const TOLD_FOR_S: f64 = 7.0;
/// An ambulance that has been held up this long, in seconds, this near, in
/// metres, lets its crew go the rest of the way on foot.
const HELD_UP_S: f64 = 8.0;
const ON_FOOT_WITHIN_M: f64 = 90.0;
/// How often the dice are thrown, in ticks.
const EVERY_TICKS: u64 = 60;
/// Mixed into the seed of who is taken ill.
const ILL_SALT: u64 = 0x006d_6564_6963;
/// The numbers ambulances have, which no place on a lane is likely to have.
const AMBULANCE_IDS: u64 = 0x616d_6200_0000_0000;

/// A request for someone near the first player to be taken ill, put in the
/// server's world as a resource by a tool or a check. It is taken on the next
/// tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TakeIll;

/// What has come of calls for an ambulance, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MedicsWatch {
    /// How many have been taken ill in this session.
    pub taken_ill: u32,
    /// How many ambulances have set out.
    pub sent: u32,
    /// How many have come to where they were wanted.
    pub arrived: u32,
    /// How many people were looked after until they were well.
    pub helped: u32,
    /// How many got first aid from a player.
    pub first_aid: u32,
    /// Where whoever was taken ill last lies, while they do.
    pub lies_at: Option<Geodetic>,
    /// Where the ambulance is, while it is wanted.
    pub ambulance: Option<Geodetic>,
    /// How many of them were run down by something fast.
    pub run_down: u32,
    /// How many calls there are now.
    pub calls: usize,
    /// How many of the crew kneel beside them.
    pub kneeling: usize,
    /// The time the last ambulance took to come, in seconds.
    pub last_took_s: f64,
}

/// One of an ambulance's crew.
pub(super) struct Medic {
    pub(super) entity: Entity,
    pub(super) place: Geodetic,
    pub(super) heading_rad: f64,
}

/// How far a call has come.
enum Stage {
    /// Nobody has set out.
    Rung,
    /// An ambulance of this number is on its way.
    Coming(u64),
    /// The crew is with them, or on its way to or from them.
    Out {
        ambulance: u64,
        crew: Vec<Medic>,
        /// How long they have looked after them, in seconds.
        treated_s: f64,
        /// Whether they are done and go back.
        done: bool,
    },
}

/// Who lies there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Patient {
    /// Somebody of the town, by their number.
    Person(u64),
    /// A player with no health left.
    Player(PeerId),
}

/// Someone who has been taken ill or badly hurt.
struct Call {
    who: Patient,
    /// Where they lie.
    place: Geodetic,
    /// Where they were taken ill, which a road leads to: they may have come to lie
    /// a little too far from it.
    fell_at: Geodetic,
    /// How long ago they went down, in seconds.
    since_s: f64,
    first_aid: bool,
    /// The player who gave it.
    first_aid_by: Option<PeerId>,
    stage: Stage,
}

/// The calls there are and what has come of them.
pub(super) struct Medics {
    pub(super) rules: EmergencyRules,
    /// The oldest first.
    calls: Vec<Call>,
    /// How many ambulances have been given a number.
    numbered: u64,
    watch: MedicsWatch,
}

impl Medics {
    pub(super) fn new(rules: EmergencyRules) -> Self {
        Self {
            rules,
            calls: Vec::new(),
            numbered: 0,
            watch: MedicsWatch::default(),
        }
    }
}

impl Medics {
    /// Whoever lies there and waits for help: a number for each, and where.
    pub(super) fn lies(&self) -> impl Iterator<Item = (u64, Geodetic)> {
        self.calls.iter().map(|call| {
            let number = match call.who {
                Patient::Person(id) => id,
                // No person has so low a number but by chance.
                Patient::Player(peer) => peer.0,
            };
            (number, call.place)
        })
    }

    /// Whether there is a call for somebody.
    pub(super) fn is_called_for(&self, who: Patient) -> bool {
        self.calls.iter().any(|call| call.who == who)
    }

    /// The players who lie ill at a place, and who gave somebody there first aid.
    pub(super) fn helps_at(&self, place: Geodetic) -> Vec<PeerId> {
        let here = |call: &&Call| apart(call.place, place).0 < AID_WITHIN_M;
        let patient = |call: &Call| match call.who {
            Patient::Player(peer) => Some(peer),
            Patient::Person(_) => None,
        };
        let calls = self.calls.iter().filter(here);
        calls
            .flat_map(|call| [patient(call), call.first_aid_by])
            .flatten()
            .collect()
    }

    /// Whether another call can be answered.
    fn has_room(&self) -> bool {
        self.calls.len() < self.rules.most_calls.max(0.0) as usize
    }
}

impl Medic {
    /// Goes towards a place over the ground for `dt` seconds. Returns whether
    /// they are there.
    pub(super) fn goes(
        &mut self,
        to: Geodetic,
        speed_m_s: f64,
        dt: f64,
        ground: &GroundTiles,
    ) -> bool {
        let frame = LocalFrame::at(self.place);
        let way = frame.to_local(to.to_ecef());
        let left_m = way.x.hypot(way.z);
        if left_m <= THERE_M {
            return true;
        }
        let share = (speed_m_s * dt / left_m).min(1.0);
        let at = frame.to_world(DVec3::new(way.x * share, 0.0, way.z * share));
        let mut place = Geodetic::from_ecef(at);
        place.height_m = ground
            .surface_m(place.latitude_rad, place.longitude_rad, self.place.height_m)
            .unwrap_or(self.place.height_m);
        self.place = place;
        self.heading_rad = way.x.atan2(-way.z);
        false
    }

    pub(super) fn show(&self, pose: StandIn, world: &mut World) {
        if let Some(transform) = world.get_mut::<Transform>(self.entity) {
            *transform = PlayServer::person_transform(self.place, self.heading_rad);
        }
        if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(self.entity)
            && *kind != pose
        {
            *kind = pose;
        }
    }
}

/// A place so far east and north of another, in metres, at the same height.
pub(super) fn from_here(place: Geodetic, east_m: f64, north_m: f64) -> Geodetic {
    let at = Geodetic::from_ecef(LocalFrame::at(place).to_world(DVec3::new(east_m, 0.0, -north_m)));
    Geodetic::new(at.latitude_rad, at.longitude_rad, place.height_m)
}

/// Where one of a crew gets out of an ambulance: behind it, on the side `side`
/// of its middle, 1 for the right.
pub(super) fn gets_out_at(ambulance: &super::traffic::Responder, side: f64) -> Geodetic {
    let (sin, cos) = ambulance.heading_rad.sin_cos();
    let back_m = ambulance.half_m.1 + GETS_OUT_BEHIND_M;
    let right_m = side * GETS_OUT_APART_M;
    from_here(
        ambulance.place,
        -sin * back_m + cos * right_m,
        -cos * back_m - sin * right_m,
    )
}

impl PlayServer {
    /// One tick of whoever has been taken ill and those who come for them.
    pub(super) fn step_medics(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let tick = context.clock.tick().0;
        let asked = context.world.remove_resource::<TakeIll>().is_some();
        if self.medics.has_room() {
            let mut rng = SeededRng::new(self.config.weather_seed ^ ILL_SALT).fork(tick);
            let is_due = tick.is_multiple_of(EVERY_TICKS)
                && rng.chance(self.medics.rules.chance(dt * EVERY_TICKS as f64));
            if asked || is_due {
                self.take_ill(&mut rng, context);
            }
        }
        let calls = std::mem::take(&mut self.medics.calls);
        for call in calls {
            if let Some(call) = self.go_on(call, dt, context) {
                self.medics.calls.push(call);
            }
        }
        let first = self.medics.calls.first();
        self.medics.watch.lies_at = first.map(|call| call.place);
        self.medics.watch.calls = self.medics.calls.len();
        context.world.insert_resource(self.medics.watch);
    }

    /// Has someone near a player go down and stay down.
    fn take_ill(&mut self, rng: &mut SeededRng, context: &mut ServerContext<'_>) {
        let near: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let Some(near) = near.get(rng.index(near.len().max(1))) else {
            return;
        };
        let within_m = self.medics.rules.within_m;
        let can_reach = |at: Geodetic| self.traffic.can_reach(at);
        let Some((who, place)) = self.town.fall_ill(*near, within_m, can_reach, rng) else {
            return;
        };
        self.medics.watch.taken_ill += 1;
        self.call_for(Patient::Person(who), place);
        self.tell_near(
            place,
            "Someone has collapsed. An ambulance has been called.",
            context,
        );
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "someone was taken ill in the street {:.0} m from a player, at {:.6}, {:.6}",
                apart(*near, place).0,
                place.latitude_rad.to_degrees(),
                place.longitude_rad.to_degrees()
            ),
        );
    }

    /// Has an ambulance be called for somebody who lies at a place.
    pub(super) fn call_for(&mut self, who: Patient, place: Geodetic) {
        self.medics.calls.push(Call {
            who,
            place,
            fell_at: place,
            since_s: 0.0,
            first_aid: false,
            first_aid_by: None,
            stage: Stage::Rung,
        });
    }

    /// Has somebody whom a vehicle knocked down at a speed lie there until an ambulance
    /// comes, if it was fast enough and one can. Returns whether they do.
    pub(super) fn run_down(&mut self, id: u64, at: Geodetic, speed_m_s: f64) -> bool {
        let rules = self.medics.rules;
        let is_bad = rules.enabled >= 0.5 && speed_m_s >= rules.hurt_from_m_s;
        if !is_bad
            || !self.medics.has_room()
            || self.medics.is_called_for(Patient::Person(id))
            || !self.traffic.can_reach(at)
            || !self.town.lies_hurt(id)
        {
            return false;
        }
        self.medics.watch.run_down += 1;
        self.call_for(Patient::Person(id), at);
        true
    }

    /// Where somebody who was called for lies, while they do.
    fn lies_there(&self, who: Patient) -> Option<Geodetic> {
        match who {
            Patient::Person(id) => self.town.lies_ill(id),
            Patient::Player(peer) => self
                .players
                .get(&peer)
                .filter(|player| player.hurt.is_some())
                .map(|player| player.place),
        }
    }

    /// Tells the players near a place something.
    pub(super) fn tell_near(&mut self, place: Geodetic, words: &str, context: &ServerContext<'_>) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for player in self.players.values_mut() {
            if apart(player.place, place).0 <= TOLD_WITHIN_M {
                player.said = Some((words.to_owned(), until_s));
            }
        }
    }

    /// Moves a call on by a tick. Returns it unless it is over.
    fn go_on(&mut self, mut call: Call, dt: f64, context: &mut ServerContext<'_>) -> Option<Call> {
        let rules = self.medics.rules;
        call.since_s += dt;
        // They may have been carried off, or left behind out of sight.
        let lies = self.lies_there(call.who);
        if let Some(place) = lies {
            call.place = place;
        }
        let better = |server: &mut Self, context: &mut ServerContext<'_>| match call.who {
            Patient::Person(id) => {
                server.town.feels_better(id);
                server.tell_near(call.place, "They are on their feet again.", context);
            }
            Patient::Player(peer) => server.wakes_in_hospital(peer, context),
        };
        match call.stage {
            _ if lies.is_none() && !matches!(call.stage, Stage::Out { done: true, .. }) => {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    "someone taken ill was left behind, and the call is over",
                );
                self.end_call(call, context);
                return None;
            }
            Stage::Rung => {
                let is_player = matches!(call.who, Patient::Player(_));
                if !is_player && call.since_s >= better_after_s(&rules, call.first_aid) {
                    better(self, context);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "no ambulance could come, and whoever was ill got up by themselves",
                    );
                    return None;
                }
                let is_time = call.since_s >= rules.sets_out_after_s
                    && context.clock.tick().0.is_multiple_of(EVERY_TICKS);
                if is_time {
                    call.stage = self.send_for(&call, context).unwrap_or(Stage::Rung);
                }
            }
            Stage::Coming(number) => {
                let ambulance = self.traffic.responder(number);
                self.medics.watch.ambulance = ambulance.map(|car| car.place);
                match ambulance {
                    Some(car) if car.is_there || is_near_enough(&car, call.place) => {
                        self.traffic.halt_responder(number);
                        let took_s = call.since_s;
                        self.medics.watch.arrived += 1;
                        self.medics.watch.last_took_s = took_s;
                        let crew = [1.0, -1.0]
                            .map(|side| self.gets_out(&car, side, CREW_COLOR, context))
                            .into();
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            &format!(
                                "an ambulance came to someone taken ill after {took_s:.0} s, \
                                 and stopped {:.0} m from them",
                                apart(car.place, call.place).0
                            ),
                        );
                        let tape = self.cordons.rules;
                        let is_in_street = self
                            .traffic
                            .is_beside_lane(call.place, tape.aid_from_lane_m.max(0.0));
                        if tape.aid_radius_m > 0.0 && is_in_street {
                            self.close_off(number, (call.place, tape.aid_radius_m), context);
                        }
                        call.stage = Stage::Out {
                            ambulance: number,
                            crew,
                            treated_s: 0.0,
                            done: false,
                        };
                    }
                    Some(_) if call.since_s < rules.better_after_s => {
                        // On after somebody who was thrown on, or who sat in what rolled on.
                        let is_due = context.clock.tick().0.is_multiple_of(EVERY_TICKS * 2);
                        if is_due && apart(call.fell_at, call.place).0 > BESIDE_ROAD_M {
                            self.traffic.redirect(number, call.place);
                            call.fell_at = call.place;
                        }
                    }
                    _ => {
                        // It ran into something, or cannot get through.
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "an ambulance did not get through, and whoever was ill got up",
                        );
                        self.traffic.dismiss_responder(number);
                        better(self, context);
                        self.medics.watch.ambulance = None;
                        return None;
                    }
                }
            }
            Stage::Out {
                ambulance: number,
                ref mut crew,
                ref mut treated_s,
                ref mut done,
            } => {
                let car = self.traffic.responder(number);
                let mut are_there = 0;
                let (kneels_m, treats_s) = match call.who {
                    Patient::Player(peer) => (self.lies_wide_m(peer), rules.treats_player_s),
                    Patient::Person(_) => (KNEELS_BESIDE_M, rules.treats_for_s(call.first_aid)),
                };
                for (medic, side) in crew.iter_mut().zip([1.0, -1.0]) {
                    // Beside them, or back where they got out.
                    let to = match (&car, *done) {
                        (Some(car), true) => gets_out_at(car, side),
                        (None, true) => medic.place,
                        (_, false) => from_here(call.place, 0.0, side * kneels_m),
                    };
                    let speed_m_s = if *done { CREW_WALKS_M_S } else { CREW_RUNS_M_S };
                    let is_there = medic.goes(to, speed_m_s, dt, &self.ground);
                    are_there += usize::from(is_there);
                    let kneels = is_there && !*done;
                    if kneels {
                        medic.heading_rad = if side > 0.0 {
                            std::f64::consts::PI
                        } else {
                            0.0
                        };
                    }
                    let pose = if kneels {
                        StandIn::Kneeling
                    } else {
                        StandIn::Person
                    };
                    medic.show(pose, context.world);
                }
                let all_there = are_there == crew.len();
                self.medics.watch.kneeling = if *done { 0 } else { are_there };
                if *done {
                    self.open_up(number, context);
                }
                if *done && all_there {
                    self.end_call(call, context);
                    return None;
                }
                if !*done && are_there > 0 {
                    *treated_s += dt;
                    if *treated_s >= treats_s {
                        *done = true;
                        self.open_up(number, context);
                        self.medics.watch.helped += 1;
                        better(self, context);
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "the crew of an ambulance had someone on their feet again",
                        );
                    }
                }
            }
        }
        Some(call)
    }

    /// Sends an ambulance to a call. Returns how the call stands then, or
    /// nothing when none can come.
    fn send_for(&mut self, call: &Call, context: &mut ServerContext<'_>) -> Option<Stage> {
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        self.medics.numbered += 1;
        let number = AMBULANCE_IDS + self.medics.numbered;
        let sent = [call.place, call.fell_at].into_iter().find_map(|to| {
            self.traffic.send_responder(
                Service::Ambulance,
                (number, to.to_ecef(), BESIDE_ROAD_M),
                &players,
                &shapes,
                context.world,
                &mut *context.ports.physics,
            )
        })?;
        self.medics.watch.sent += 1;
        let station = self.traffic.station_for(call.place);
        if let Some(words) =
            station.map(|(name, _)| format!("An ambulance has set out from {name}."))
        {
            self.tell_near(call.place, &words, context);
        }
        let from_m = self
            .traffic
            .responder(sent)
            .map_or(0.0, |car| apart(car.place, call.place).0);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("an ambulance set out {from_m:.0} m from someone taken ill"),
        );
        Some(Stage::Coming(sent))
    }

    /// Has one of a crew get out.
    pub(super) fn gets_out(
        &self,
        car: &super::traffic::Responder,
        side: f64,
        color: [f32; 4],
        context: &mut ServerContext<'_>,
    ) -> Medic {
        let place = gets_out_at(car, side);
        let look = Appearance::Figure {
            kind: StandIn::Person,
            size: self.person_size(),
            color,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let at = Self::person_transform(place, car.heading_rad);
        let (entity, _) = spawn_replicated(context.world, at, look);
        Medic {
            entity,
            place,
            heading_rad: car.heading_rad,
        }
    }

    /// Lets everyone who came to a call go.
    fn end_call(&mut self, call: Call, context: &mut ServerContext<'_>) {
        let number = match call.stage {
            Stage::Rung => None,
            Stage::Coming(number) => Some(number),
            Stage::Out {
                ambulance, crew, ..
            } => {
                for medic in crew {
                    context.world.despawn(medic.entity);
                }
                Some(ambulance)
            }
        };
        if let Some(number) = number {
            self.open_up(number, context);
            self.traffic.dismiss_responder(number);
        }
        self.medics.watch.ambulance = None;
        self.medics.watch.kneeling = 0;
    }

    /// How far from the middle of a player who lies there the crew kneels, in metres: beside
    /// the car, for one who sits in it.
    fn lies_wide_m(&self, peer: PeerId) -> f64 {
        let player = self.players.get(&peer);
        let is_inside = player.is_some_and(|player| !on_foot(player));
        if is_inside {
            KNEELS_BESIDE_CAR_M
        } else {
            KNEELS_BESIDE_M
        }
    }

    /// The call whose patient a player on foot may give first aid, by its place among them.
    fn may_give_aid(&self, player: &super::Player) -> Option<usize> {
        let on_foot = player.is_on_own_feet();
        self.medics.calls.iter().position(|call| {
            on_foot
                && !call.first_aid
                && !matches!(call.stage, Stage::Out { .. })
                && apart(player.place, call.place).0 <= AID_WITHIN_M
        })
    }

    /// What a player beside someone taken ill is told.
    pub(super) fn aid_prompt(&self, player: &super::Player) -> Option<String> {
        self.may_give_aid(player)
            .map(|_| "Press E to give first aid".to_owned())
    }

    /// Whoever those words are about.
    pub(super) fn aid_sight(&self, player: &super::Player) -> Option<Sight> {
        let call = self.medics.calls.get(self.may_give_aid(player)?)?;
        Some(Sight::spot(call.place, 0.0, LYING_M))
    }

    /// The use key beside someone taken ill. Returns whether it was for that.
    pub(super) fn give_aid(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let player = self.players.get(&peer);
        let Some(index) = player.and_then(|player| self.may_give_aid(player)) else {
            return false;
        };
        let Some(call) = self.medics.calls.get_mut(index) else {
            return false;
        };
        call.first_aid = true;
        call.first_aid_by = Some(peer);
        let who = call.who;
        self.medics.watch.first_aid += 1;
        let said = match who {
            Patient::Person(id) => {
                self.note_deed(peer, id, ow_agents::Deed::Helped);
                if let Some(at) = self.town.place_of(id) {
                    let seconds = context.clock.simulated_seconds();
                    (self.town).turn_to(ow_agents::Event::Rescue, at, &[id], seconds);
                }
                "You laid them on their side and they breathe easily."
            }
            Patient::Player(other) => {
                self.helped_by_player(other, context);
                "You had them on their feet again."
            }
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((
                said.to_owned(),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player gave first aid to someone taken ill",
        );
        true
    }
}

/// Whether the crew of an ambulance that is held up goes on by foot.
pub(super) fn is_near_enough(car: &super::traffic::Responder, to: Geodetic) -> bool {
    car.stood_s > HELD_UP_S && apart(car.place, to).0 < ON_FOOT_WITHIN_M
}

/// How long someone lies whom nobody comes for, in seconds.
fn better_after_s(rules: &EmergencyRules, first_aid: bool) -> f64 {
    let whole_s = rules.better_after_s.max(0.0);
    if first_aid {
        whole_s * rules.after_first_aid.clamp(0.0, 1.0)
    } else {
        whole_s
    }
}
