//! Pushing people over, and the law's answer to harm.
//!
//! A player on foot can push whoever stands just in front of them: that
//! person sits down a step back and is up again in a moment. Pushes and
//! knock-downs draw the law's attention. A little earns a warning; more
//! sends an officer, who sets out on foot from a road some way off,
//! runs to the player and hands out a penalty. A player who drives is
//! followed by a police car with its siren on: whoever stops for it is
//! stopped, and after whoever gets out the officer gets out as well. A player who stays far
//! enough away for long enough is lost. Nobody is arrested or hurt.
//! All of it is in the `conflict` and `law` rules.

use super::knock::PUSHED_HIGH;
use super::{Town, apart, offset};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::ragdoll::Fall;
use crate::play::server::traffic::{BESIDE_ROAD_M, Responder, Service};
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Deed, SearchEnd, Standing, Thrown};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, Transform, Vec3, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};

/// The colour of an officer's uniform.
const OFFICER_COLOR: [f32; 4] = [0.08, 0.10, 0.28, 1.0];
/// How long an officer stays beside a player they have stopped, in seconds.
const OFFICER_STAYS_S: f64 = 6.0;
/// How long a player is told what the law has done, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// How far from someone on foot an officer gets out of their car, in metres.
const GETS_OUT_WITHIN_M: f64 = 45.0;
/// A police car slower than this has stopped, for an officer to get out, in
/// seconds of standing still.
const STOOD_S: f64 = 0.4;
/// How often a police car is told where the player is, in ticks.
const TOLD_EVERY_TICKS: u64 = 60;
/// A player who drives slower than this has pulled over, in metres per second.
const PULLED_OVER_M_S: f64 = 1.5;
/// How far a player who drives off gets from an officer on foot before a car
/// takes over, in metres.
const CAR_TAKES_OVER_M: f64 = 80.0;
/// How near a police car tells a player who drives on to stop, in metres.
const TOLD_WITHIN_M: f64 = 60.0;
/// The numbers police cars have, which no place on a lane is likely to have.
const POLICE_CAR_IDS: u64 = 0x636f_7000_0000_0000;
/// How far above and below them a player can push someone, in metres.
const PUSH_HEIGHT_M: f64 = 1.5;

/// A request for the law to look for the first player, as if they had done
/// harm, put in the server's world as a resource by a tool or a check. It is
/// taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seek;

/// What the law has done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LawWatch {
    /// How many times a player has pushed someone over.
    pub pushes: u32,
    /// How many warnings have been given.
    pub warnings: u32,
    /// How many times an officer has set out.
    pub searches: u32,
    /// How many times an officer has stopped a player.
    pub stopped: u32,
    /// How many times a player has been lost.
    pub lost: u32,
    /// What players have been made to pay on being stopped, in cents.
    pub penalties_cents: i64,
    /// How many times a police car has set out.
    pub cars_sent: u32,
    /// How many times a player has pulled over for one.
    pub pulled_over: u32,
    /// Where the police cars after players are.
    pub cars: Vec<Geodetic>,
    /// Where the officers are, in their cars or out of them.
    pub officers: Vec<Geodetic>,
    /// How far the last officer to stop a player set out from them, in metres.
    pub last_set_out_m: f64,
    /// How long the last officer to stop a player took to arrive, in seconds.
    pub last_arrival_s: f64,
}

/// An officer coming for a player.
pub(in crate::play::server) struct Officer {
    /// Whom they are coming for.
    peer: PeerId,
    place: Geodetic,
    /// The compass direction they face, in radians.
    heading_rad: f64,
    /// Their figure, while they are on foot.
    entity: Option<Entity>,
    /// The number of the police car they came in.
    car: Option<u64>,
    /// How long the player has stood near that car, in seconds.
    beside_s: f64,
    /// How far from the player they set out, in metres.
    set_out_m: f64,
    /// How long they have been coming, in seconds.
    coming_s: f64,
    /// Once they have stopped the player: the seconds they stay.
    stays_s: Option<f64>,
}

impl Town {
    /// Whoever on their feet stands nearest in front of someone at `from`
    /// facing `heading_rad`, within reach of a push, as things stood at the
    /// tick `seen`, or now when it is 0.
    pub(super) fn in_front(&self, from: Geodetic, heading_rad: f64, seen: u64) -> Option<usize> {
        let rules = self.conflict;
        let (ahead_east, ahead_north) = heading_rad.sin_cos();
        self.people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.composure.can_be_knocked())
            .filter_map(|(index, person)| {
                let stood = person.trail.at(seen).unwrap_or(person.place);
                let (over_m, up_m) = apart(from, stood);
                if over_m > rules.push_reach_m || up_m.abs() > PUSH_HEIGHT_M {
                    return None;
                }
                let pusher = person.frame.to_local(from.to_ecef());
                let there = person.frame.to_local(stood.to_ecef());
                let (east, north) = (there.x, -there.z);
                let ahead = (east - pusher.x) * ahead_east + (north + pusher.z) * ahead_north;
                (ahead > 0.0).then_some((index, over_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Pushes over whoever stands nearest in front of someone at
    /// `from` facing `heading_rad`, as things stood at the tick `seen`, or
    /// now when it is 0. Returns where that person stands and their number.
    fn push(&mut self, from: Geodetic, heading_rad: f64, seen: u64) -> Option<(Geodetic, u64)> {
        let rules = self.conflict;
        let (ahead_east, ahead_north) = heading_rad.sin_cos();
        let index = self.in_front(from, heading_rad, seen)?;
        let person = self.people.get_mut(index)?;
        if !person.composure.push(&rules) {
            return None;
        }
        let (east, north) = person.local();
        person.thrown = Some(Thrown::pushed(
            (east, north, person.place.height_m),
            heading_rad,
            &rules,
        ));
        let along = DVec3::new(ahead_east, 0.0, -ahead_north);
        person.fall = Some(Fall {
            velocity: person.frame.direction_to_world(along).as_vec3()
                * rules.push_m_s.max(0.0) as f32,
            topple: PUSHED_HIGH,
            facing_rad: person.heading_rad,
        });
        person.heading_rad = heading_rad;
        Some((person.place, person.id))
    }

    /// A place on a road about `from_m` metres from `player`, for an
    /// officer to set out from; straight behind where the player faces
    /// when no road is known.
    fn officer_start(&self, player: Geodetic, facing_rad: f64, from_m: f64) -> Geodetic {
        let on_a_road = self
            .stretches
            .values()
            .flatten()
            .flat_map(|stretch| {
                stretch
                    .line
                    .iter()
                    .zip(&stretch.heights)
                    .map(|(point, height_m)| offset(&stretch.frame, point.0, point.1, *height_m))
            })
            .map(|place| (place, (apart(player, place).0 - from_m).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        match on_a_road {
            Some((place, off_m)) if off_m < from_m * 0.5 => place,
            _ => {
                let frame = LocalFrame::at(player);
                offset(
                    &frame,
                    -facing_rad.sin() * from_m,
                    -facing_rad.cos() * from_m,
                    player.height_m,
                )
            }
        }
    }

    /// Moves an officer towards `target` for `dt` seconds, over the ground.
    fn officer_runs(
        officer: &mut Officer,
        target: Geodetic,
        speed_m_s: f64,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let frame = LocalFrame::at(officer.place);
        let to = frame.to_local(target.to_ecef());
        let (east, north) = (to.x, -to.z);
        let left = hypot(east, north);
        if left > 1e-6 {
            let step = (speed_m_s.max(0.0) * dt).min(left);
            let mut place = offset(
                &frame,
                east / left * step,
                north / left * step,
                officer.place.height_m,
            );
            place.height_m = ground
                .surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
                .unwrap_or(target.height_m);
            officer.place = place;
            officer.heading_rad = east.atan2(north);
        }
        if let Some(transform) = officer
            .entity
            .and_then(|entity| world.get_mut::<Transform>(entity))
        {
            *transform = PlayServer::person_transform(officer.place, officer.heading_rad);
        }
    }
}

impl PlayServer {
    /// The push control: a player on their feet pushes over whoever
    /// stands just in front of them, as they saw it: `seen_tick` is the
    /// tick their screen was showing, or 0 for now.
    pub(in crate::play::server) fn push_pressed(
        &mut self,
        peer: PeerId,
        seen_tick: u64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let on_foot = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.composure.is_down();
        if !on_foot {
            return;
        }
        let Some((at, id)) = self
            .town
            .push(player.place, player.character.facing_rad, seen_tick)
        else {
            return;
        };
        self.note_deed(peer, id, Deed::Harmed);
        self.town.law_watch.pushes += 1;
        let within_m = self.town.conflict.push_seen_within_m;
        let ran = self.town.frighten(at, within_m);
        let follows = self.offend_by(peer, id, self.town.law.push_heat, context);
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((
                format!("You pushed someone over.{follows}"),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player pushed someone over; {ran} people hurried away; {} pushed over \
                 in this session",
                self.town.law_watch.pushes
            ),
        );
    }

    /// The same as [`Self::offend`] for something done to somebody. Stopping a thief is no offence.
    pub(super) fn offend_by(
        &mut self,
        peer: PeerId,
        id: u64,
        heat: f64,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        if self.town.is_thief(id) {
            return "";
        }
        self.offend(peer, heat, context)
    }

    /// Adds to the attention a player has drawn, warns them or sends an
    /// officer, and returns what to tell them about it: nothing, or a
    /// sentence with a space before it.
    pub(in crate::play::server) fn offend(
        &mut self,
        peer: PeerId,
        heat: f64,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        let rules = self.town.law;
        let Some(player) = self.players.get_mut(&peer) else {
            return "";
        };
        match player.attention.offend(heat, &rules) {
            None | Some(Standing::Unnoticed) => "",
            Some(Standing::Warned) => {
                self.town.law_watch.warnings += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    "someone called the police about a player, who was warned",
                );
                " Someone has called the police."
            }
            Some(Standing::Sought) => {
                let (place, facing_rad) = (player.place, player.character.facing_rad);
                self.town.law_watch.searches += 1;
                if player.driving.is_some()
                    && let Some((car, from)) = self.send_police_car(place, context)
                {
                    self.town.officers.push(Officer {
                        peer,
                        place: from,
                        heading_rad: 0.0,
                        entity: None,
                        car: Some(car),
                        beside_s: 0.0,
                        set_out_m: apart(place, from).0,
                        coming_s: 0.0,
                        stays_s: None,
                    });
                    return " A police car is on its way.";
                }
                let start =
                    self.town
                        .officer_start(place, facing_rad, rules.officer_from_m.max(0.0));
                let set_out_m = apart(place, start).0;
                let entity = self.officer_figure(start, context);
                self.town.officers.push(Officer {
                    peer,
                    place: start,
                    heading_rad: 0.0,
                    entity: Some(entity),
                    car: None,
                    beside_s: 0.0,
                    set_out_m,
                    coming_s: 0.0,
                    stays_s: None,
                });
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("an officer set out on foot {set_out_m:.0} m from a player"),
                );
                " An officer is on the way."
            }
        }
    }

    /// Puts an officer on foot at a place.
    fn officer_figure(&self, at: Geodetic, context: &mut ServerContext<'_>) -> Entity {
        let size = self.person_size();
        let (entity, _) = spawn_replicated(
            context.world,
            Self::person_transform(at, 0.0),
            Appearance::Figure {
                kind: StandIn::Person,
                size: Vec3::new(size.x, size.y, size.z),
                color: OFFICER_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
        );
        entity
    }

    /// Sends a police car to a place, if the rules have them and a road leads
    /// there. Returns its number and where it sets out.
    fn send_police_car(
        &mut self,
        to: Geodetic,
        context: &mut ServerContext<'_>,
    ) -> Option<(u64, Geodetic)> {
        if self.town.law.cars < 0.5 {
            return None;
        }
        let number = POLICE_CAR_IDS + u64::from(self.town.law_watch.cars_sent);
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        let car = self.traffic.send_responder(
            Service::Police,
            (number, to.to_ecef(), BESIDE_ROAD_M),
            &players,
            &shapes,
            context.world,
            &mut *context.ports.physics,
        )?;
        let from = self.traffic.responder(car)?.place;
        self.town.law_watch.cars_sent += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a police car set out {:.0} m from a player",
                apart(from, to).0
            ),
        );
        Some((car, from))
    }

    /// One tick of an officer in a police car on the way to a player at
    /// `player`, who drives at `driving_m_s` or is on foot. Returns whether the
    /// player has pulled over for it.
    fn officer_drives(
        &mut self,
        officer: &mut Officer,
        (player, driving_m_s): (Geodetic, Option<f64>),
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let car: Option<Responder> = officer.car.and_then(|car| self.traffic.responder(car));
        let Some(car) = car else {
            // It is a wreck, or gone: on by foot from there.
            officer.car = None;
            officer.entity = Some(self.officer_figure(officer.place, context));
            return false;
        };
        officer.place = car.place;
        officer.heading_rad = car.heading_rad;
        let away_m = apart(car.place, player).0;
        let stands = car.is_there || car.stood_s > STOOD_S;
        let gets_out = match driving_m_s {
            None => stands && (away_m < GETS_OUT_WITHIN_M || car.is_there),
            Some(_) => false,
        };
        if gets_out {
            if let Some(number) = officer.car {
                self.traffic.halt_responder(number);
            }
            // By the driver's door, on the left.
            let (sin, cos) = car.heading_rad.sin_cos();
            let out_m = car.half_m.0 + 0.6;
            officer.place = offset(
                &LocalFrame::at(car.place),
                -cos * out_m,
                sin * out_m,
                car.place.height_m,
            );
            officer.entity = Some(self.officer_figure(officer.place, context));
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("an officer got out of a police car {away_m:.0} m from a player"),
            );
            return false;
        }
        if context.clock.tick().0.is_multiple_of(TOLD_EVERY_TICKS)
            && let Some(number) = officer.car
            && !(car.is_there && away_m < GETS_OUT_WITHIN_M * 0.5)
        {
            self.traffic.redirect(number, player);
        }
        let rules = self.town.law;
        let slow = driving_m_s.is_some_and(|speed| speed < PULLED_OVER_M_S);
        officer.beside_s = if slow && away_m < rules.pulls_over_within_m {
            officer.beside_s + dt
        } else {
            0.0
        };
        officer.beside_s >= rules.pulls_over_s
    }

    /// Tells a player who drives on in front of a police car to pull over.
    fn tell_to_stop(
        &mut self,
        officer: &Officer,
        (place, driving_m_s): (Geodetic, Option<f64>),
        now: f64,
    ) {
        let drives_on = driving_m_s.is_some_and(|speed| speed >= PULLED_OVER_M_S);
        if drives_on
            && apart(officer.place, place).0 < TOLD_WITHIN_M
            && let Some(player) = self.players.get_mut(&officer.peer)
            && player
                .said
                .as_ref()
                .is_none_or(|(_, until_s)| *until_s < now)
        {
            player.said = Some((
                "Police! Pull over and stop.".to_owned(),
                now + TOLD_FOR_S * 0.5,
            ));
        }
    }

    /// Has a car take over from an officer on foot when the player drives
    /// away from them.
    fn car_takes_over(
        &mut self,
        officer: &mut Officer,
        player: Geodetic,
        context: &mut ServerContext<'_>,
    ) {
        if !context.clock.tick().0.is_multiple_of(TOLD_EVERY_TICKS)
            || apart(officer.place, player).0 < CAR_TAKES_OVER_M
        {
            return;
        }
        // Their own, if they came in one, or another.
        let own = officer
            .car
            .filter(|car| self.traffic.redirect(*car, player));
        let car = own.or_else(|| self.send_police_car(player, context).map(|(car, _)| car));
        if let Some(car) = car {
            if let Some(left) = officer.car.filter(|left| *left != car) {
                self.traffic.dismiss_responder(left);
            }
            officer.car = Some(car);
            officer.beside_s = 0.0;
            if let Some(entity) = officer.entity.take() {
                context.world.despawn(entity);
            }
        }
    }

    /// Has an officer go, and their car drive off.
    fn officer_goes(&mut self, officer: &Officer, world: &mut World) {
        if let Some(entity) = officer.entity {
            world.despawn(entity);
        }
        if let Some(car) = officer.car {
            self.traffic.dismiss_responder(car);
        }
    }

    /// One tick of the law: attention fades, officers run to their
    /// players, stop them or lose them, and go.
    pub(in crate::play::server) fn step_law(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.law;
        let now = context.clock.simulated_seconds();
        if context.world.remove_resource::<Seek>().is_some()
            && let Some(peer) = self.players.keys().next().copied()
        {
            self.offend(peer, rules.sought_at, context);
        }
        let mut officers = std::mem::take(&mut self.town.officers);
        officers.retain_mut(|officer| {
            let Some((place, driving_m_s)) = self.players.get(&officer.peer).map(|player| {
                let speed = f64::from(player.speed_m_s.abs());
                (player.place, player.driving.map(|_| speed))
            }) else {
                self.officer_goes(officer, context.world);
                return false;
            };
            if let Some(stays_s) = &mut officer.stays_s {
                *stays_s -= dt;
                if *stays_s <= 0.0 {
                    self.officer_goes(officer, context.world);
                    return false;
                }
                return true;
            }
            officer.coming_s += dt;
            let apart_m = if officer.entity.is_none() {
                let pulled_over = self.officer_drives(officer, (place, driving_m_s), dt, context);
                if pulled_over {
                    self.town.law_watch.pulled_over += 1;
                    0.0
                } else {
                    self.tell_to_stop(officer, (place, driving_m_s), now);
                    // Driving past somebody is not stopping them.
                    apart(officer.place, place).0.max(rules.reach_m + 1.0)
                }
            } else {
                if driving_m_s.is_some() {
                    self.car_takes_over(officer, place, context);
                }
                if officer.entity.is_some() {
                    Town::officer_runs(
                        officer,
                        place,
                        rules.officer_m_s,
                        dt,
                        &self.ground,
                        context.world,
                    );
                }
                apart(officer.place, place).0
            };
            let Some(player) = self.players.get_mut(&officer.peer) else {
                return true;
            };
            match player.attention.pass(dt, Some(apart_m), &rules) {
                None => true,
                Some(SearchEnd::Stopped { penalty_cents }) => {
                    // A penalty is owed whether or not it can be paid.
                    player.inventory.money_cents -= penalty_cents;
                    player.said = Some((
                        format!(
                            "An officer stopped you. Penalty: {}.",
                            money_text(penalty_cents)
                        ),
                        now + TOLD_FOR_S,
                    ));
                    let watch = &mut self.town.law_watch;
                    watch.stopped += 1;
                    watch.penalties_cents += penalty_cents;
                    watch.last_set_out_m = officer.set_out_m;
                    watch.last_arrival_s = officer.coming_s;
                    officer.stays_s = Some(OFFICER_STAYS_S);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "an officer who set out {:.0} m away reached a player after \
                             {:.0} s; the penalty was {}",
                            officer.set_out_m,
                            officer.coming_s,
                            money_text(penalty_cents)
                        ),
                    );
                    true
                }
                Some(SearchEnd::Lost) => {
                    player.said = Some(("The police have lost you.".to_owned(), now + TOLD_FOR_S));
                    self.town.law_watch.lost += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "an officer lost a player {apart_m:.0} m away after {:.0} s",
                            officer.coming_s
                        ),
                    );
                    self.officer_goes(officer, context.world);
                    false
                }
            }
        });
        for (peer, player) in &mut self.players {
            let coming = officers
                .iter()
                .any(|officer| officer.peer == *peer && officer.stays_s.is_none());
            if !coming {
                player.attention.pass(dt, None, &rules);
            }
        }
        self.town.law_watch.cars = officers
            .iter()
            .filter_map(|officer| Some(self.traffic.responder(officer.car?)?.place))
            .collect();
        self.town.law_watch.officers = officers.iter().map(|officer| officer.place).collect();
        self.town.officers = officers;
        if self
            .town
            .watch_ticks
            .is_multiple_of(super::knock::WATCH_EVERY_TICKS)
        {
            context.world.insert_resource(self.town.law_watch.clone());
        }
    }
}
