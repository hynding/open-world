//! Police crews who close off a place where something bad has happened.
//!
//! When a building or a part of a bridge comes down, a road falls in or a car is wrecked near
//! a player, a police car comes with two officers. They put tape round the place, wide enough
//! for what lies there, and stand before it while the street is shut. After a while they take
//! it down and drive off. One crew is out at a time.

use super::PlayServer;
use super::medics::{CREW_WALKS_M_S, Medic, from_here, gets_out_at};
use super::town::apart;
use super::town::law::{OFFICER_COLOR, POLICE_CAR_IDS};
use super::traffic::{Responder, Service};
use crate::ServerContext;
use ow_destruction::SceneRules;
use ow_geo::{Geodetic, LocalFrame};
use ow_port_telemetry::Severity;
use ow_session::StandIn;

/// How often it is tried to send a car, in ticks.
const EVERY_TICKS: u64 = 60;
/// The first number of the cars that come to such places, past those after a player.
const CAR_IDS: u64 = POLICE_CAR_IDS | 0x1000_0000;
/// How far beyond the tape a car stops, and how far before it an officer stands, in metres.
const STOPS_BEYOND_M: f64 = 9.0;
const STANDS_BEYOND_M: f64 = 1.2;
/// How far apart the two stand round the tape, in radians to each side of the car.
const STANDS_ASIDE_RAD: f64 = 0.45;
/// How much farther from a road than the tape runs a place may lie, in metres.
const ROAD_BEYOND_M: f64 = 20.0;
/// What is nearer to a place than this is the same one, in metres.
const SAME_PLACE_M: f64 = 60.0;
/// How long a car that came near is held up before its crew goes on by foot, in seconds, and
/// from how far beyond the tape they do, in metres.
const HELD_UP_S: f64 = 6.0;
const ON_FOOT_BEYOND_M: f64 = 45.0;

/// What has happened at a place that is closed off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneKind {
    /// A building or a wing of one has come down.
    Building,
    /// A part of a bridge has.
    Bridge,
    /// A road has fallen in.
    Sinkhole,
    /// A car was wrecked.
    Crash,
}

impl SceneKind {
    /// What it is, as the log says it.
    const fn name(self) -> &'static str {
        match self {
            Self::Building => "a fallen building",
            Self::Bridge => "a fallen bridge",
            Self::Sinkhole => "a road that fell in",
            Self::Crash => "a wrecked car",
        }
    }

    /// What players near it are told once it is closed off.
    const fn words(self) -> &'static str {
        match self {
            Self::Building => "The police have closed the street round the fallen building.",
            Self::Bridge => "The police have closed the road by the fallen bridge.",
            Self::Sinkhole => "The police have closed the road round the hole.",
            Self::Crash => "The police have closed the road round the crash.",
        }
    }
}

/// How police crews closed places off in a session, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SceneWatch {
    /// How many such places were reported, and how many cars set out.
    pub reported: u32,
    /// See [`SceneWatch::reported`].
    pub sent: u32,
    /// How many crews got there, and how many were done and left.
    pub arrived: u32,
    /// See [`SceneWatch::arrived`].
    pub left: u32,
    /// Where the last one is, and how far from there its tape runs, in metres.
    pub place: Option<(Geodetic, f64)>,
    /// How many officers stand before the tape.
    pub standing: usize,
}

/// What is asked of the police by putting it in the server's world: to close a place off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReportScene {
    /// Its middle.
    pub place: Geodetic,
    /// How far what lies there reaches, in metres.
    pub reaches_m: f64,
    /// What happened there.
    pub kind: SceneKind,
}

/// How far a crew has come.
enum Stage {
    /// Nobody has set out.
    Reported,
    /// A car of this number is on its way.
    Coming(u64),
    /// The officers are out of it.
    Out {
        car: u64,
        officers: Vec<Medic>,
        /// How long they have been, in seconds.
        for_s: f64,
        /// Whether they are done and go back.
        done: bool,
    },
}

struct Scene {
    place: Geodetic,
    radius_m: f64,
    kind: SceneKind,
    since_s: f64,
    stage: Stage,
}

/// The place the police see to and those they have seen to.
#[derive(Default)]
pub(super) struct Scenes {
    pub(super) rules: SceneRules,
    now: Option<Scene>,
    /// Where they were last, and until when they do not come there again, in seconds of the
    /// session.
    seen_to: Vec<(Geodetic, f64)>,
    watch: SceneWatch,
}

impl Scenes {
    pub(super) fn new(rules: SceneRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }
}

impl PlayServer {
    /// Has the police hear of a place, if it is near enough to a player, no crew is out and a
    /// road leads there.
    pub(super) fn report_scene(&mut self, asked: ReportScene, context: &mut ServerContext<'_>) {
        let rules = self.scenes.rules;
        let now_s = context.clock.simulated_seconds();
        self.scenes.seen_to.retain(|(_, until_s)| *until_s > now_s);
        if rules.enabled < 0.5 || self.scenes.now.is_some() {
            return;
        }
        let (latitude, longitude) = (asked.place.latitude_rad, asked.place.longitude_rad);
        // The tape stands on the ground under it.
        let Some(height_m) = self.ground.height_m(latitude, longitude) else {
            return;
        };
        let place = Geodetic {
            height_m,
            ..asked.place
        };
        let is_seen_to = |(at, _): &(Geodetic, f64)| apart(*at, place).0 < SAME_PLACE_M;
        let near_m = self
            .players
            .values()
            .map(|player| apart(player.place, place).0)
            .fold(f64::INFINITY, f64::min);
        let radius_m = rules.radius_m(asked.reaches_m);
        if near_m > rules.within_m
            || self.scenes.seen_to.iter().any(is_seen_to)
            || !self.traffic.can_come_near(place, radius_m + ROAD_BEYOND_M)
        {
            return;
        }
        self.scenes.watch.reported += 1;
        self.scenes.watch.place = Some((place, radius_m));
        self.scenes.now = Some(Scene {
            place,
            radius_m,
            kind: asked.kind,
            since_s: 0.0,
            stage: Stage::Reported,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the police hear of {} {near_m:.0} m from a player, at {:.6}, {:.6}",
                asked.kind.name(),
                place.latitude_deg(),
                place.longitude_deg()
            ),
        );
    }

    /// One tick of the police at places they close off.
    pub(super) fn step_scenes(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if let Some(asked) = context.world.remove_resource::<ReportScene>() {
            self.report_scene(asked, context);
        }
        if let Some(scene) = self.scenes.now.take() {
            let place = scene.place;
            self.scenes.now = self.see_to(scene, dt, context);
            if self.scenes.now.is_none() {
                let until_s = context.clock.simulated_seconds() + self.scenes.rules.rests_s;
                self.scenes.seen_to.push((place, until_s));
                self.scenes.watch.standing = 0;
            }
        }
        context.world.insert_resource(self.scenes.watch);
    }

    /// Moves a place on by a tick. Returns it unless the police are done with it.
    fn see_to(
        &mut self,
        mut scene: Scene,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Scene> {
        let rules = self.scenes.rules;
        scene.since_s += dt;
        match &mut scene.stage {
            Stage::Reported => {
                if scene.since_s > rules.gives_up_after_s {
                    return None;
                }
                let is_time = context.clock.tick().0.is_multiple_of(EVERY_TICKS);
                if is_time && scene.since_s >= rules.sets_out_after_s {
                    let to = (scene.place, scene.radius_m + ROAD_BEYOND_M);
                    if let Some(car) = self.send_to_scene(to, context) {
                        scene.stage = Stage::Coming(car);
                    }
                }
            }
            Stage::Coming(number) => {
                let number = *number;
                let car = self.traffic.responder(number);
                match car {
                    Some(car) if is_there(&car, &scene) => {
                        self.traffic.halt_responder(number);
                        self.scenes.watch.arrived += 1;
                        let officers = [1.0, -1.0]
                            .map(|side| self.gets_out(&car, side, OFFICER_COLOR, context))
                            .into();
                        self.close_off(number, (scene.place, scene.radius_m), context);
                        self.tell_near(scene.place, scene.kind.words(), context);
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            &format!(
                                "a police car came to {} after {:.0} s and stopped {:.0} m from it",
                                scene.kind.name(),
                                scene.since_s,
                                apart(car.place, scene.place).0
                            ),
                        );
                        scene.stage = Stage::Out {
                            car: number,
                            officers,
                            for_s: 0.0,
                            done: false,
                        };
                    }
                    Some(_) if scene.since_s < rules.gives_up_after_s => {}
                    _ => {
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "a police car did not get through to close a place off",
                        );
                        self.traffic.dismiss_responder(number);
                        return None;
                    }
                }
            }
            Stage::Out {
                car: number,
                officers,
                for_s,
                done,
            } => {
                let car = self.traffic.responder(*number);
                *for_s += dt;
                // Without a car to go back to they leave at once.
                if *for_s >= rules.stays_s && !*done {
                    *done = true;
                    self.open_up(*number, context);
                }
                let mut are_there = 0;
                for (officer, side) in officers.iter_mut().zip([1.0, -1.0]) {
                    let to = match (&car, *done) {
                        (Some(car), true) => gets_out_at(car, side),
                        (None, true) => officer.place,
                        (car, false) => {
                            let from = car.as_ref().map_or(officer.place, |car| car.place);
                            stands_at(&scene.place, scene.radius_m, from, side)
                        }
                    };
                    let is_there = officer.goes(to, CREW_WALKS_M_S, dt, &self.ground);
                    are_there += usize::from(is_there);
                    if is_there && !*done {
                        // With their back to what lies there.
                        let out = LocalFrame::at(scene.place).to_local(officer.place.to_ecef());
                        officer.heading_rad = out.x.atan2(-out.z);
                    }
                    officer.show(StandIn::Person, context.world);
                }
                self.scenes.watch.standing = if *done { 0 } else { are_there };
                if *done && are_there == officers.len() {
                    for officer in officers {
                        context.world.despawn(officer.entity);
                    }
                    self.traffic.dismiss_responder(*number);
                    self.scenes.watch.left += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("the police open the road by {} again", scene.kind.name()),
                    );
                    return None;
                }
            }
        }
        Some(scene)
    }

    /// Sends a police car to within so many metres of a place. Returns its number.
    fn send_to_scene(
        &mut self,
        (to, beside_m): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> Option<u64> {
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        let number = CAR_IDS + u64::from(self.scenes.watch.sent);
        let car = self.traffic.send_responder(
            Service::Police,
            (number, to.to_ecef(), beside_m),
            &players,
            &shapes,
            context.world,
            &mut *context.ports.physics,
        )?;
        self.scenes.watch.sent += 1;
        let from_m = self
            .traffic
            .responder(car)
            .map_or(0.0, |car| apart(car.place, to).0);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a police car sets out {from_m:.0} m away to close a place off"),
        );
        Some(car)
    }
}

/// Whether a car is as near to a place as it is to come: a little before where the tape is
/// to go, or as far as it gets.
fn is_there(car: &Responder, scene: &Scene) -> bool {
    let away_m = apart(car.place, scene.place).0;
    let is_held_up = car.stood_s > HELD_UP_S && away_m < scene.radius_m + ON_FOOT_BEYOND_M;
    car.is_there || away_m < scene.radius_m + STOPS_BEYOND_M || is_held_up
}

/// Where one of two officers stands before the tape round a place, on the side their car is.
fn stands_at(place: &Geodetic, radius_m: f64, car: Geodetic, side: f64) -> Geodetic {
    let way = LocalFrame::at(*place).to_local(car.to_ecef());
    let turn = way.x.atan2(-way.z) + side * STANDS_ASIDE_RAD;
    let out_m = radius_m + STANDS_BEYOND_M;
    from_here(*place, turn.sin() * out_m, turn.cos() * out_m)
}
