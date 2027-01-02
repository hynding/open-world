//! Pushing people over, and the law's answer to harm.
//!
//! A player on foot can push whoever stands just in front of them: that
//! person sits down a step back and is up again in a moment. Pushes and
//! knock-downs draw the law's attention, and so does harm to things if somebody sees it. A
//! little earns a warning; more sends an officer, who sets out on foot from a road some way
//! off, runs to the player and hands out a penalty for what they did. A player who drives is
//! followed by a police car with its siren on, and so is one who sits in a friend's car: the
//! friend at the wheel is told to pull over, and is sought as well for driving on. Whoever stops for it is stopped, and after
//! whoever gets out the officer gets out as well. Worse harm brings more officers and in the
//! end a helicopter (see [`super::lookout`]), and ends at the police station.
//!
//! Officers know where a player is while one of them sees them. Out of their sight, behind
//! a building or far away, a player is looked for where they were seen last, and has got
//! away after a while. An officer who comes up to somebody on foot holds them fast for a
//! moment; whoever breaks free is sought for that as well. Into a building they follow by its doors and stairs (see
//! [`super::indoors`]). Nobody is hurt or held for long. All of it is in the `conflict` and
//! `law` rules.

use super::indoors::{PLACES_A_TICK, Rooms, faces};
use super::knock::PUSHED_HIGH;
use super::{Town, apart, offset};
use crate::play::GroundTiles;
use crate::play::server::damage::Damage;
use crate::play::server::noise::Hearsay;
use crate::play::server::ragdoll::Fall;
use crate::play::server::traffic::{BESIDE_ROAD_M, Responder, Service};
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Deed, LawRules, Offence, Search, SearchEnd, Standing, Thrown, looks_at};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, Transform, Vec3, hypot};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;

/// The colour of an officer's uniform.
pub(in crate::play::server) const OFFICER_COLOR: [f32; 4] = [0.08, 0.10, 0.28, 1.0];
/// How long an officer stays beside a player they have stopped, in seconds.
const OFFICER_STAYS_S: f64 = 6.0;
/// How long a player is told what the law has done, in seconds.
pub(super) const TOLD_FOR_S: f64 = 8.0;
/// How far from someone on foot an officer gets out of their car, in metres.
const GETS_OUT_WITHIN_M: f64 = 45.0;
/// A police car this near someone on foot stops wherever it is, in metres.
const PULLS_UP_WITHIN_M: f64 = 25.0;
/// A police car slower than this has stopped, for an officer to get out, in
/// seconds of standing still.
const STOOD_S: f64 = 0.4;
/// How often a police car is told where the player is, in ticks.
const TOLD_EVERY_TICKS: u64 = 60;
/// A player who drives slower than this has pulled over, in metres per second.
pub(super) const PULLED_OVER_M_S: f64 = 1.5;
/// How far a player who drives off gets from an officer on foot before a car
/// takes over, in metres.
const CAR_TAKES_OVER_M: f64 = 80.0;
/// How near a police car tells a player who drives on to stop, in metres.
const TOLD_WITHIN_M: f64 = 60.0;
/// How much farther off each further officer on foot sets out, in metres.
const FROM_FARTHER_M: f64 = 30.0;
/// How often another officer is sent when more are wanted, in ticks.
const SENDS_EVERY_TICKS: u64 = 180;
/// How many officers are wanted when a helicopter comes too.
const HELICOPTER_FROM: u8 = 3;
/// How often an officer looks whether something hides the player, in ticks.
const SEES_EVERY_TICKS: u64 = 10;
/// How long a player who is told to pull over has to do so, in seconds, and how long after
/// it was held against them it is again.
const GIVEN_TO_STOP_S: f64 = 9.0;
const FLEES_AGAIN_AFTER_S: f64 = 16.0;
/// How long after they stopped a player an officer takes them to the station, in seconds.
const TAKEN_IN_AFTER_S: f64 = 4.0;
/// How far from a player in their hands an officer stands, in metres.
const HOLDS_AT_M: f64 = 0.7;
/// How far behind the one who pushes somebody may stand whom it is no offence to stop, in metres:
/// beside them, in a scuffle.
const BESIDE_M: f64 = 0.6;
/// As many names of things an officer found are told; of more only how many they are.
const NAMES_FOUND: usize = 3;
/// How near to where they look an officer has to come, in metres, on foot and in a car.
const LOOKED_WITHIN_M: f64 = 2.5;
/// The same inside a building, where a wall or a floor may be between.
const INSIDE_WITHIN_M: f64 = 1.0;
/// How far up or down an officer inside stops somebody, in metres.
const STOPS_UP_M: f64 = 1.0;
/// How long they try to come to one such place, in seconds.
const LOOKS_FOR_S: f64 = 9.0;
/// How high the eyes of an officer on foot are, and what one in a car sees over, in metres.
const EYES_M: f64 = 1.6;
const EYES_IN_CAR_M: f64 = 2.2;
/// How far ahead an officer who runs looks for a wall, and how high, in metres.
const FEELS_M: f64 = 1.4;
const FEELS_UP_M: f64 = 1.0;
/// The turns they try to get round one, in radians, to the side they tried last first.
const TURNS_RAD: [f64; 6] = [0.0, 0.5, 1.0, 1.5, 2.1, 2.7];
/// Whoever has not come nearer for so long goes through what is in the way, in seconds.
const HELD_UP_S: f64 = 12.0;
/// The numbers police cars have, which no place on a lane is likely to have.
pub(in crate::play::server) const POLICE_CAR_IDS: u64 = 0x636f_7000_0000_0000;
/// How far above and below them a player can push someone, in metres.
const PUSH_HEIGHT_M: f64 = 1.5;

/// A request for the law to look for the first player, as if they had done
/// harm, put in the server's world as a resource by a tool or a check. It is
/// taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seek;

/// Asks whether somebody at a place would see the first player there is, put in the server's
/// world as a resource by a tool or a check. The next tick answers with [`SeenFrom`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookFrom(pub Geodetic);

/// Whether the player was seen from the place of the last [`LookFrom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SeenFrom(pub bool);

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
    /// How many times the police on patrol saw a player drive too fast or over a red light.
    pub seen_driving: u32,
    /// How many times the police have closed the road ahead of a player.
    pub blocks: u32,
    /// Where they did last.
    pub last_block: Option<Geodetic>,
    /// How many of their cars stand across a road now.
    pub blocking: usize,
    /// How many times something against the law was done with nobody to see it.
    pub unseen: u32,
    /// How many times a player was taken to a police station.
    pub taken_in: u32,
    /// How many times an officer has found something on a player that was not theirs.
    pub found: u32,
    /// How many times an officer has taken hold of a player.
    pub held: u32,
    /// How many times a player has broken free of one.
    pub broke_free: u32,
    /// How many helicopters have set out.
    pub helicopters_sent: u32,
    /// Where the helicopters are.
    pub helicopters: Vec<Geodetic>,
    /// Whether an officer sees a player they look for.
    pub is_seen: bool,
    /// How many times an officer has gone into a building after a player.
    pub went_in: u32,
    /// How far the last officer to stop a player set out from them, in metres.
    pub last_set_out_m: f64,
    /// How long the last officer to stop a player took to arrive, in seconds.
    pub last_arrival_s: f64,
}

/// How near to a player whom they see an officer on foot shouts at them, in metres, and how
/// long after that they do again, in seconds.
const SHOUTS_WITHIN_M: f64 = 18.0;
const SHOUTS_EVERY_S: f64 = 9.0;

/// An officer coming for a player.
pub(in crate::play::server) struct Officer {
    /// Whom they are coming for.
    pub(super) peer: PeerId,
    pub(super) place: Geodetic,
    /// The compass direction they face, in radians.
    pub(super) heading_rad: f64,
    /// Their figure, while they are on foot.
    pub(super) entity: Option<Entity>,
    /// The number of the police car they came in.
    car: Option<u64>,
    /// How long the player has stood near that car, in seconds.
    beside_s: f64,
    /// How far from the player they set out, in metres.
    pub(super) set_out_m: f64,
    /// How long they have been coming, in seconds.
    coming_s: f64,
    /// Once they have stopped the player: the seconds they stay.
    pub(super) stays_s: Option<f64>,
    /// Whether they take the player to the station then.
    takes_in: bool,
    /// The player in their hands.
    grip: Option<Grip>,
    /// How long they still need after the player broke free, in seconds.
    shaken_s: f64,
    /// Whether they see the player.
    pub(super) sees: bool,
    looks: Looks,
    /// The way about the building they are in.
    pub(super) rooms: Rooms,
    /// How long they have told the player to pull over, in seconds; less than nothing for a
    /// while after it was held against them.
    told_s: f64,
    /// When they may shout at the player once more, in seconds of play.
    shouts_from_s: f64,
}

impl Officer {
    /// What they do, and why, for whoever looks at them closely. `name_of` is what a player is
    /// called.
    pub(super) fn told(&self, name_of: &dyn Fn(PeerId) -> String) -> (String, Vec<String>) {
        let whom = name_of(self.peer);
        let doing = if self.grip.is_some() {
            format!("holds {whom}")
        } else if self.stays_s.is_some() {
            format!("has stopped {whom}")
        } else if self.sees {
            format!("goes after {whom}")
        } else {
            format!("looks for {whom}")
        };
        let mut why = vec![format!("{whom} drew the attention of the police")];
        why.push(if self.sees {
            format!("they see {whom}")
        } else if self.looks.is_there {
            format!("they do not see {whom}, and look about where that was last")
        } else {
            format!("they do not see {whom}, and go to where that was last")
        });
        (doing, why)
    }
}

/// An officer's hold on a player.
#[derive(Debug, Clone, Copy, Default)]
struct Grip {
    /// How long they still hold on, in seconds.
    left_s: f64,
    /// How many times the player has tried to jump, and whether they try to just now.
    tries: u32,
    is_trying: bool,
}

/// How an officer who does not see the player looks for them.
#[derive(Debug, Clone, Copy, Default)]
struct Looks {
    /// Whether they have come to where the player was seen last.
    is_there: bool,
    /// How many places they have looked at since, and how long they have tried to come to
    /// the next, in seconds.
    step: u32,
    tries_s: f64,
    /// Which side they go round walls by, 1 for the right and -1 for the left.
    side: f64,
    /// The nearest they have come to where they go, in metres, and how long ago, in seconds.
    nearest_m: Option<f64>,
    held_s: f64,
}

impl Looks {
    /// Where to look next for whoever was seen last at `last`.
    /// Who looks for somebody inside has to come to the same storey.
    fn place(
        &mut self,
        last: Geodetic,
        (own, is_inside): (Geodetic, bool),
        rules: &LawRules,
        dt: f64,
    ) -> Geodetic {
        if !self.is_there {
            let (away_m, up_m) = apart(own, last);
            self.is_there = if is_inside {
                away_m <= INSIDE_WITHIN_M && up_m.abs() < INSIDE_WITHIN_M
            } else {
                away_m <= LOOKED_WITHIN_M
            };
            return last;
        }
        let (east, north) = looks_at(self.step, rules.search_within_m);
        let place = offset(&LocalFrame::at(last), east, north, last.height_m);
        self.tries_s += dt;
        if self.tries_s > LOOKS_FOR_S || apart(own, place).0 <= LOOKED_WITHIN_M {
            self.step += 1;
            self.tries_s = 0.0;
            (self.nearest_m, self.held_s) = (None, 0.0);
        }
        place
    }
}

impl Town {
    /// Whether no officer is after a player.
    pub(in crate::play::server) fn is_law_idle(&self) -> bool {
        self.officers.is_empty()
    }

    /// Whether one of the officers who are after a player sees them.
    pub(super) fn is_seen_by_officers(&self, peer: PeerId) -> bool {
        let mut after = self.officers.iter();
        after.any(|it| it.peer == peer && it.stays_s.is_none() && it.sees)
    }
}

impl Officer {
    /// One at `place` who sets out after a player who is at `to`.
    fn sent_after(peer: PeerId, to: Geodetic, place: Geodetic) -> Self {
        Self {
            peer,
            place,
            heading_rad: 0.0,
            entity: None,
            car: None,
            beside_s: 0.0,
            set_out_m: apart(to, place).0,
            coming_s: 0.0,
            stays_s: None,
            takes_in: false,
            grip: None,
            shaken_s: 0.0,
            sees: false,
            looks: Looks::default(),
            rooms: Rooms::default(),
            told_s: 0.0,
            shouts_from_s: 0.0,
        }
    }

    /// Where they are, in their car or out of it.
    pub(super) fn stands_at(&self) -> Geodetic {
        self.place
    }

    /// Where they look from.
    fn eyes(&self) -> Geodetic {
        let up_m = if self.entity.is_some() {
            EYES_M
        } else {
            EYES_IN_CAR_M
        };
        let at = self.place;
        Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + up_m)
    }

    /// Has them shout at the player to stand still, unless they did a moment ago or sit in
    /// their car.
    pub(super) fn shouts(&mut self, seconds: f64, noise: &mut Hearsay) {
        if self.entity.is_some() && seconds >= self.shouts_from_s {
            self.shouts_from_s = seconds + SHOUTS_EVERY_S;
            noise.make(NoiseKind::Shout, self.eyes().to_ecef(), 0.0);
        }
    }

    /// Whether they have come to where the player was seen last and look round.
    pub(super) fn is_looking(&self) -> bool {
        self.looks.is_there && !self.sees
    }

    /// They can come no nearer to where the player was seen last.
    pub(super) fn has_come_near(&mut self) {
        self.looks.is_there = true;
    }

    /// Somebody has told them where the player is now.
    pub(super) fn looks_anew(&mut self) {
        self.looks = Looks::default();
        self.rooms.looks_anew();
    }

    /// Has their figure stand where they are.
    pub(super) fn draws(&self, world: &mut World) {
        let figure = self.entity;
        if let Some(transform) = figure.and_then(|entity| world.get_mut::<Transform>(entity)) {
            *transform = PlayServer::person_transform(self.place, self.heading_rad);
        }
    }

    /// Runs towards `target` for `dt` seconds, over the ground and round what is built and what
    /// large things stand about. One
    /// whom nothing gets any nearer goes through it in the end.
    pub(super) fn runs(
        &mut self,
        target: Geodetic,
        speed_m_s: f64,
        dt: f64,
        (ground, damage): (&GroundTiles, &Damage),
        physics: &dyn PhysicsPort,
        world: &mut World,
    ) {
        let frame = LocalFrame::at(self.place);
        let to = frame.to_local(target.to_ecef());
        let (east, north) = (to.x, -to.z);
        let left_m = hypot(east, north);
        if self
            .looks
            .nearest_m
            .is_none_or(|least_m| left_m < least_m - 0.5)
        {
            self.looks.nearest_m = Some(left_m);
            self.looks.held_s = 0.0;
        } else {
            self.looks.held_s += dt;
            if self.looks.held_s > HELD_UP_S * 1.5 {
                self.looks.nearest_m = None;
            }
        }
        if left_m > 1e-6 {
            let straight_rad = east.atan2(north);
            let feet = DVec3::new(0.0, FEELS_UP_M, 0.0);
            let is_free = |heading_rad: f64| {
                let way = DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos());
                let way = frame.direction_to_world(way).as_vec3();
                let reach_m = FEELS_M.min(left_m);
                let hit = physics.raycast(frame.to_world(feet), way, reach_m, None);
                hit.is_none_or(|hit| !ground.is_town(hit.body) && !damage.hides(hit.body))
            };
            let side = if self.looks.side == 0.0 {
                1.0
            } else {
                self.looks.side
            };
            let turns = TURNS_RAD
                .iter()
                .map(|turn| turn * side)
                .chain(TURNS_RAD.iter().map(|turn| -turn * side));
            let turned = (self.looks.held_s < HELD_UP_S)
                .then(|| turns.into_iter().find(|turn| is_free(straight_rad + turn)))
                .flatten()
                .unwrap_or(0.0);
            if turned != 0.0 {
                self.looks.side = turned.signum();
            }
            let heading_rad = straight_rad + turned;
            let step_m = (speed_m_s.max(0.0) * dt).min(left_m);
            let mut place = offset(
                &frame,
                heading_rad.sin() * step_m,
                heading_rad.cos() * step_m,
                self.place.height_m,
            );
            place.height_m = ground
                .surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
                .unwrap_or(target.height_m);
            self.place = place;
            self.heading_rad = heading_rad;
        }
        self.draws(world);
    }
}

impl Town {
    /// Whoever on their feet stands nearest in front of someone at `from`
    /// facing `heading_rad`, within reach of a push, as things stood at the
    /// tick `seen`, or now when it is 0. Where somebody whom it is no offence to stop is among
    /// them it is them, so that nobody knocks over the one they walk beside instead.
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
                let is_spared = !self.is_thief(person.id);
                let from_m = if is_spared { 0.0 } else { -BESIDE_M };
                (ahead > from_m).then_some((index, is_spared, over_m))
            })
            .min_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)))
            .map(|(index, ..)| index)
    }

    /// Pushes over whoever stands nearest in front of someone at
    /// `from` facing `heading_rad`, as things stood at the tick `seen`, or
    /// now when it is 0. Returns where that person stands and their number.
    fn push(&mut self, from: Geodetic, heading_rad: f64, seen: u64) -> Option<(Geodetic, u64)> {
        let rules = self.conflict;
        let index = self.in_front(from, heading_rad, seen)?;
        let person = self.people.get_mut(index)?;
        person
            .is_pushed_over(heading_rad, &rules)
            .then_some((person.place, person.id))
    }

    /// A place on a road about `from_m` metres from `player`, for an
    /// officer to set out from; straight behind where the player faces
    /// when no road is known.
    pub(super) fn officer_start(&self, player: Geodetic, facing_rad: f64, from_m: f64) -> Geodetic {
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
}

impl super::Person {
    /// Goes over from a push towards a compass direction, in radians. Returns whether they did.
    pub(super) fn is_pushed_over(
        &mut self,
        heading_rad: f64,
        rules: &ow_agents::ConflictRules,
    ) -> bool {
        if !self.composure.push(rules) {
            return false;
        }
        let (east, north) = self.local();
        self.thrown = Some(Thrown::pushed(
            (east, north, self.place.height_m),
            heading_rad,
            rules,
        ));
        let along = DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos());
        self.fall = Some(Fall {
            velocity: self.frame.direction_to_world(along).as_vec3()
                * rules.push_m_s.max(0.0) as f32,
            topple: PUSHED_HIGH,
            facing_rad: self.heading_rad,
        });
        self.heading_rad = heading_rad;
        true
    }
}

impl super::Town {
    /// Notes that a player did something against the law and nobody knows.
    pub(super) fn note_unseen(&mut self) {
        self.law_watch.unseen += 1;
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
            && player.along.is_none()
            && !player.composure.is_down();
        let (place, facing_rad) = (player.place, player.character.facing_rad);
        if !on_foot || self.is_kept_from_harming(peer, context.clock.simulated_seconds()) {
            return;
        }
        let Some((at, id)) = self.town.push(place, facing_rad, seen_tick) else {
            return;
        };
        self.note_deed(peer, id, Deed::Harmed);
        self.town.law_watch.pushes += 1;
        let within_m = self.town.conflict.push_seen_within_m;
        let ran = self.town.frighten(at, within_m);
        let follows = self.offend_by(peer, id, Offence::Push, context);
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
        offence: Offence,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        if self.town.is_thief(id) {
            return "";
        }
        self.offend(peer, offence, context)
    }

    /// The same as [`Self::offend`] for harm to something whose owner is not about: nothing
    /// comes of it when nobody is near enough to see it.
    pub(in crate::play::server) fn offend_if_seen(
        &mut self,
        peer: PeerId,
        offence: Offence,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        if self.town.law.enabled < 0.5 {
            return "";
        }
        let Some(place) = self.players.get(&peer).map(|player| player.place) else {
            return "";
        };
        if self.has_witness(place, context.ports.physics.as_ref()) {
            return self.offend(peer, offence, context);
        }
        self.town.law_watch.unseen += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player did something against the law and nobody saw it",
        );
        " Nobody saw it."
    }

    /// Adds to the attention a player has drawn, warns them or sends an
    /// officer, and returns what to tell them about it: nothing, or a
    /// sentence with a space before it.
    pub(in crate::play::server) fn offend(
        &mut self,
        peer: PeerId,
        offence: Offence,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        self.offend_times(peer, offence, 1.0, context)
    }

    /// The same for something so many times as bad.
    pub(super) fn offend_times(
        &mut self,
        peer: PeerId,
        offence: Offence,
        times: f64,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        if self.practises(peer) {
            return "";
        }
        let rules = self.town.law;
        let raised = self
            .players
            .get_mut(&peer)
            .and_then(|player| player.attention.commit(offence, times, &rules));
        self.answers(peer, raised, context)
    }

    /// Does what the law does when what it makes of a player has changed.
    pub(super) fn answers(
        &mut self,
        peer: PeerId,
        raised: Option<Standing>,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        let Some(player) = self.players.get(&peer) else {
            return "";
        };
        // Whoever saw it says where the player is.
        let place = player.place;
        match raised {
            None | Some(Standing::Unnoticed) => "",
            Some(Standing::Warned) => {
                self.town.law_watch.warnings += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    "someone called the police about a player, who was warned",
                );
                // Nobody comes for this one, so nobody is waited for.
                " Once more, and the police will come."
            }
            Some(Standing::Sought(1)) => {
                self.town.law_watch.searches += 1;
                self.town.last_seen.insert(peer, place);
                if self.send_officer(peer, false, context) {
                    " A police car is on its way."
                } else {
                    " An officer is on the way."
                }
            }
            Some(Standing::Sought(wanted)) => {
                let is_new = self.town.officers.iter().all(|it| it.peer != peer);
                self.town.last_seen.insert(peer, place);
                if is_new {
                    self.town.law_watch.searches += 1;
                    self.send_officer(peer, false, context);
                }
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("the police want {wanted} officers after a player"),
                );
                " More police are on their way."
            }
        }
    }

    /// Sends one more officer after a player, by car if they drive or if `by_car` says
    /// so. Returns whether it is by car.
    pub(super) fn send_officer(
        &mut self,
        peer: PeerId,
        by_car: bool,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.town.law;
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let to = self
            .town
            .last_seen
            .get(&peer)
            .copied()
            .unwrap_or(player.place);
        let facing_rad = player.character.facing_rad;
        let officer = |place: Geodetic| Officer::sent_after(peer, to, place);
        if (player.is_in_car() || by_car)
            && let Some((car, from)) = self.send_police_car(to, context)
        {
            self.town.officers.push(Officer {
                car: Some(car),
                ..officer(from)
            });
            return true;
        }
        let before = self.town.officers.iter().filter(|it| it.peer == peer);
        let from_m = rules.officer_from_m.max(0.0) + before.count() as f64 * FROM_FARTHER_M;
        let start = self.town.officer_start(to, facing_rad, from_m);
        let mut officer = officer(start);
        officer.entity = Some(self.officer_figure(start, 0.0, context));
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "an officer set out on foot {:.0} m from a player",
                officer.set_out_m
            ),
        );
        self.town.officers.push(officer);
        false
    }

    /// Has the police car of a number, which is on patrol, go after a player.
    pub(super) fn patrol_follows(&mut self, peer: PeerId, number: u64) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Some(car) = self.traffic.responder(number) else {
            return;
        };
        self.town.officers.push(Officer {
            car: Some(number),
            sees: true,
            ..Officer::sent_after(peer, player.place, car.place)
        });
    }

    /// Sends as many officers as are wanted after each player, one at a time, and the
    /// helicopter.
    fn reinforce(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(SENDS_EVERY_TICKS) {
            return;
        }
        let rules = self.town.law;
        let wanted: Vec<(PeerId, u8)> = self
            .players
            .iter()
            .filter_map(|(peer, player)| match player.attention.standing(&rules) {
                Standing::Sought(wanted) => Some((*peer, wanted)),
                _ => None,
            })
            .collect();
        for (peer, wanted) in wanted {
            let out = self.town.officers.iter().filter(|it| it.peer == peer);
            if out.count() < usize::from(wanted) {
                self.send_officer(peer, wanted > 1, context);
            }
            let has_eye = self.town.eyes.iter().any(|eye| eye.peer == peer);
            if wanted >= HELICOPTER_FROM && rules.helicopter >= 0.5 && !has_eye {
                self.send_helicopter(peer, context);
            }
        }
    }

    /// Puts an officer on foot at a place, who faces a compass direction, in radians.
    pub(super) fn officer_figure(
        &self,
        at: Geodetic,
        faces_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> Entity {
        let size = self.person_size();
        let (entity, _) = spawn_replicated(
            context.world,
            Self::person_transform(at, faces_rad),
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

    /// One tick of an officer in a police car on the way to `target`, where the player is or
    /// is thought to be, who drives at `driving_m_s` or is on foot. Returns whether the
    /// player has pulled over for it.
    fn officer_drives(
        &mut self,
        officer: &mut Officer,
        (target, driving_m_s): (Geodetic, Option<f64>),
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let car: Option<Responder> = officer.car.and_then(|car| self.traffic.responder(car));
        let Some(car) = car else {
            // It is a wreck, or gone: on by foot from there.
            officer.car = None;
            officer.entity = Some(self.officer_figure(officer.place, officer.heading_rad, context));
            return false;
        };
        officer.place = car.place;
        officer.heading_rad = car.heading_rad;
        let away_m = apart(car.place, target).0;
        let stands = car.is_there || car.stood_s > STOOD_S;
        // After whoever is on foot, and to look round where they were.
        let on_foot = driving_m_s.is_none() || !officer.sees && officer.looks.is_there;
        if on_foot && stands && (away_m < GETS_OUT_WITHIN_M || car.is_there) {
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
            officer.entity = Some(self.officer_figure(officer.place, officer.heading_rad, context));
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("an officer got out of a police car {away_m:.0} m from a player"),
            );
            return false;
        }
        if car.is_there {
            officer.looks.is_there = true;
        }
        if context.clock.tick().0.is_multiple_of(TOLD_EVERY_TICKS)
            && let Some(number) = officer.car
            && !(car.is_there && away_m < GETS_OUT_WITHIN_M * 0.5)
        {
            let passes = driving_m_s.is_none() && officer.sees && away_m < PULLS_UP_WITHIN_M;
            if passes && !car.is_there {
                self.traffic.pull_up(number);
            } else {
                self.traffic.redirect(number, target);
            }
        }
        let rules = self.town.law;
        let slow = driving_m_s.is_some_and(|speed| speed < PULLED_OVER_M_S);
        officer.beside_s = if slow && officer.sees && away_m < rules.pulls_over_within_m {
            officer.beside_s + dt
        } else {
            0.0
        };
        officer.beside_s >= rules.pulls_over_s
    }

    /// Tells a player who drives on in front of a police car to pull over. Whoever goes on
    /// all the same makes it worse.
    fn tell_to_stop(
        &mut self,
        officer: &mut Officer,
        (place, driving_m_s): (Geodetic, Option<f64>),
        (now, dt): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        let drives_on = driving_m_s.is_some_and(|speed| speed >= PULLED_OVER_M_S);
        if !drives_on || !officer.sees || apart(officer.place, place).0 >= TOLD_WITHIN_M {
            return;
        }
        officer.told_s += dt;
        // It is for whoever is at the wheel to stop.
        let sought = self.players.get(&officer.peer);
        let wheel = sought.and_then(|player| self.driver_of(player));
        let wheel = wheel.unwrap_or(officer.peer);
        let mut follows = "";
        if officer.told_s >= GIVEN_TO_STOP_S {
            officer.told_s = -FLEES_AGAIN_AFTER_S;
            follows = self.offend(wheel, Offence::Flee, context);
        }
        if let Some(player) = self.players.get_mut(&wheel)
            && (!follows.is_empty()
                || player
                    .said
                    .as_ref()
                    .is_none_or(|(_, until_s)| *until_s < now))
        {
            player.said = Some((
                format!("Police! Pull over and stop.{follows}"),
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

    /// How far off a player is seen now, in metres: less in the dark, and less for one who
    /// keeps low.
    fn seen_within_m(&self, player: &Player, is_night: bool) -> f64 {
        let rules = &self.town.law;
        let dark = if is_night { rules.night_sight } else { 1.0 };
        // Headlights are seen from afar.
        let is_in_car = player.is_in_car();
        let low = if !is_in_car && player.character.is_low() {
            rules.low_sight
        } else {
            1.0
        };
        let dark = if is_in_car { 1.0 } else { dark };
        rules.lose_beyond_m.max(0.0) * dark.clamp(0.0, 1.0) * low.clamp(0.0, 1.0)
    }

    /// Moves officers who go after a player on by a tick, with where the player is, how fast
    /// they drive and where to look for them. Returns how far the nearest who can stop them
    /// is from them, in metres.
    fn officer_comes(
        &mut self,
        officer: &mut Officer,
        (place, driving_m_s): (Geodetic, Option<f64>),
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> f64 {
        let rules = self.town.law;
        let now = context.clock.simulated_seconds();
        officer.coming_s += dt;
        if officer.shaken_s > 0.0 {
            officer.shaken_s -= dt;
            return apart(officer.place, place).0.max(rules.reach_m + 1.0);
        }
        let last = self.town.last_seen.get(&officer.peer);
        let last = last.copied().unwrap_or(place);
        let target = if officer.sees {
            officer.looks_anew();
            place
        } else {
            let own = (officer.place, officer.rooms.is_target_in);
            officer.looks.place(last, own, &rules, dt)
        };
        if officer.entity.is_none() {
            if self.officer_drives(officer, (target, driving_m_s), dt, context) {
                self.town.law_watch.pulled_over += 1;
                return 0.0;
            }
            self.tell_to_stop(officer, (place, driving_m_s), (now, dt), context);
            // Driving past somebody is not stopping them.
            return apart(officer.place, place).0.max(rules.reach_m + 1.0);
        }
        if driving_m_s.is_some() {
            self.car_takes_over(officer, target, context);
        }
        // Through the rooms of the building they lost the player in, and then round it.
        let looks_through = officer.is_looking() && officer.rooms.is_in && !officer.rooms.is_done;
        let to = (!looks_through).then_some(target);
        if officer.entity.is_some() && !self.goes_inside(officer, to, dt, context) {
            officer.runs(
                target,
                rules.officer_m_s,
                dt,
                (&self.ground, &self.damage),
                context.ports.physics.as_ref(),
                context.world,
            );
        }
        let (apart_m, up_m) = apart(officer.place, place);
        let is_inside = officer.rooms.is_in || officer.rooms.is_target_in;
        let is_level = !is_inside || up_m.abs() < STOPS_UP_M;
        // Nobody is stopped through a wall, or a floor.
        if officer.sees && is_level {
            apart_m
        } else {
            apart_m.max(rules.reach_m + 1.0)
        }
    }

    /// An officer has stopped a player: they pay for what they did, and the rest go.
    fn is_stopped(
        &mut self,
        officer: &mut Officer,
        (penalty_cents, worst, to_station): (i64, Option<Offence>, bool),
        context: &mut ServerContext<'_>,
    ) {
        let to_station = to_station && !self.config.police_stations.is_empty();
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let why = worst.map_or(String::new(), |worst| format!(" for {}", worst.words()));
        let rules = self.town.law;
        let can_hold = officer.entity.is_some() && rules.holds_s > 0.0;
        let held = self.players.get(&officer.peer);
        let is_held = can_hold && held.is_some_and(Self::has_hands_free);
        let (found_cents, found) = self.look_through(officer.peer, context);
        let penalty_cents = penalty_cents + found_cents;
        if let Some(player) = self.players.get_mut(&officer.peer) {
            // A penalty is owed whether or not it can be paid.
            player.inventory.money_cents -= penalty_cents;
            player.said = Some((
                format!(
                    "An officer stopped you{why}.{found} Penalty: {}.{}{}",
                    money_text(penalty_cents),
                    if to_station {
                        " They take you to the station."
                    } else {
                        ""
                    },
                    if is_held && rules.struggles >= 1.0 {
                        " They hold you fast. Jump again and again to break free."
                    } else {
                        ""
                    }
                ),
                until_s,
            ));
        }
        let watch = &mut self.town.law_watch;
        watch.stopped += 1;
        watch.penalties_cents += penalty_cents;
        watch.last_set_out_m = officer.set_out_m;
        watch.last_arrival_s = officer.coming_s;
        officer.takes_in = to_station;
        let stays_s = if to_station {
            TAKEN_IN_AFTER_S
        } else {
            OFFICER_STAYS_S
        };
        officer.stays_s = Some(stays_s);
        officer.grip = None;
        if is_held {
            watch.held += 1;
            officer.stays_s = Some(stays_s.max(rules.holds_s));
            officer.grip = Some(Grip {
                left_s: rules.holds_s,
                ..Grip::default()
            });
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "an officer who set out {:.0} m away reached a player after \
                 {:.0} s; the penalty was {}{why}",
                officer.set_out_m,
                officer.coming_s,
                money_text(penalty_cents)
            ),
        );
    }

    /// Has an officer look through the bag and the car of a player they have stopped, and take
    /// what is not theirs. Returns what that adds to the penalty, in cents, and what is said of
    /// it after a space.
    fn look_through(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> (i64, String) {
        let rules = self.town.law;
        if rules.searches < 0.5 {
            return (0, String::new());
        }
        let (found, in_car) = self.gives_up_stolen(peer, rules.searches_car_m);
        let count: u32 = found.iter().map(|(_, count)| *count).sum();
        if count == 0 {
            return (0, String::new());
        }
        self.town.law_watch.found += 1;
        let dollars = (rules.found_dollars.max(0.0) * f64::from(count))
            .min(rules.found_most_dollars.max(0.0));
        let mut names: Vec<&str> = found.iter().map(|(item, _)| self.name_of(item)).collect();
        names.dedup();
        let what = if names.len() > NAMES_FOUND {
            format!("{count} things")
        } else {
            names.join(", ")
        };
        let line = format!("an officer took back {count} things that were not a player's");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        let said = if in_car {
            format!(" They look through your bag and your car and take back: {what}.")
        } else {
            format!(" They look through your bag and take back: {what}.")
        };
        ((dollars * 100.0).round() as i64, said)
    }

    /// The officer on foot nearest a player who sees them and comes for them, within `reach_m`
    /// metres, by their place in the list.
    pub(super) fn officer_to_talk_to(
        &self,
        peer: PeerId,
        here: Geodetic,
        reach_m: f64,
    ) -> Option<usize> {
        let officers = self.town.officers.iter().enumerate();
        officers
            .filter(|(_, it)| {
                it.peer == peer && it.sees && it.entity.is_some() && it.stays_s.is_none()
            })
            .map(|(index, it)| (index, apart(it.place, here)))
            .filter(|(_, (away_m, up_m))| *away_m <= reach_m && up_m.abs() < STOPS_UP_M * 3.0)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(index, _)| index)
    }

    /// An officer is done with a player, and stays a moment; the others who were after them go.
    pub(super) fn officer_ends_search(
        &mut self,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) {
        let mut officers = std::mem::take(&mut self.town.officers);
        if let Some(officer) = officers.get_mut(index) {
            officer.stays_s = Some(OFFICER_STAYS_S);
            officer.grip = None;
        }
        officers.retain(|officer| {
            let goes = officer.peer == peer && officer.stays_s.is_none();
            if goes {
                self.officer_goes(officer, context.world);
            }
            !goes
        });
        self.town.officers = officers;
        self.town.last_seen.remove(&peer);
    }

    /// Whether an officer has hold of a player, or takes them to the station.
    pub(in crate::play::server) fn is_held_by_police(&self, peer: PeerId) -> bool {
        let mut officers = self.town.officers.iter();
        officers.any(|it| it.peer == peer && (it.takes_in || it.grip.is_some()))
    }

    /// Notes what a player whom an officer holds does to break free.
    pub(in crate::play::server) fn struggles(&mut self, peer: PeerId, jumps: bool) {
        let held = self.town.officers.iter_mut().filter(|it| it.peer == peer);
        for grip in held.filter_map(|officer| officer.grip.as_mut()) {
            grip.tries += u32::from(jumps && !grip.is_trying);
            grip.is_trying = jumps;
        }
    }

    /// One tick of an officer's hold on a player. Returns whether they broke free.
    fn holds_fast(&mut self, officer: &mut Officer, dt: f64, world: &mut World) -> bool {
        let rules = self.town.law;
        let Some(grip) = officer.grip.as_mut() else {
            return false;
        };
        let held = self.players.get(&officer.peer);
        let Some(player) = held.filter(|player| Self::has_hands_free(player)) else {
            officer.grip = None;
            return false;
        };
        let has_broken = rules.struggles >= 1.0 && f64::from(grip.tries) >= rules.struggles;
        grip.left_s -= dt;
        if has_broken || (grip.left_s <= 0.0 && !officer.takes_in) {
            officer.grip = None;
            // Or the word that they are held would stay when they no longer are.
            if let Some(player) = self.players.get_mut(&officer.peer)
                && let Some((told, _)) = player.said.as_mut()
                && !has_broken
            {
                "The officer lets you go.".clone_into(told);
            }
            return has_broken;
        }
        // An arm's length off, face to face.
        let to = LocalFrame::at(officer.place).to_local(player.place.to_ecef());
        let (east, north) = (to.x, -to.z);
        let apart_m = hypot(east, north);
        if apart_m > 1e-3 {
            let goes_m = (apart_m - HOLDS_AT_M).clamp(0.0, rules.officer_m_s.max(0.0) * dt);
            let share = goes_m / apart_m;
            let up_m = player.place.height_m - officer.place.height_m;
            let at = officer.place.height_m + up_m * share;
            officer.place = offset(
                &LocalFrame::at(officer.place),
                east * share,
                north * share,
                at,
            );
            officer.heading_rad = east.atan2(north);
        }
        officer.draws(world);
        false
    }

    /// Has a player who broke free be sought once more, for that.
    fn has_broken_free(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let rules = self.town.law;
        self.town.law_watch.broke_free += 1;
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let _ = player.attention.commit(Offence::Flee, 1.0, &rules);
        let _ = player.attention.offend(rules.sought_at, &rules);
        player.said = Some(("You broke free. Run!".to_owned(), until_s));
        self.town.last_seen.insert(peer, player.place);
        let log = &mut context.ports.telemetry;
        log.log(Severity::Info, "play", "a player broke free of an officer");
    }

    /// Takes a player to the nearest police station, where they are let go.
    fn lets_go_at_station(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let Some(from) = self.players.get(&peer).map(|player| player.place) else {
            return;
        };
        let stations = self.config.police_stations.iter();
        let area = self.config.area;
        let stations = stations.filter(|station| {
            let at = station.place;
            area.is_none_or(|area| area.contains(at.latitude_rad, at.longitude_rad))
        });
        let Some(station) = crate::play::server::hurt::nearest(stations, from).cloned() else {
            return;
        };
        self.let_go_of(peer, context);
        self.put_at(peer, station.place, station.heading_rad);
        self.town.law_watch.taken_in += 1;
        if let Some(player) = self.players.get_mut(&peer) {
            player.deck_m = None;
            player.aloft_m = None;
            player.said = Some((
                format!("The police took you to {} and let you go.", station.name),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player was taken to {}, {:.0} m away, and let go",
                station.name,
                apart(from, station.place).0
            ),
        );
        self.tell_friends(
            peer,
            "was taken to the police station and let go.",
            context.clock.simulated_seconds(),
        );
    }

    /// One tick of the law: attention fades, officers go after their
    /// players by what they see, stop them or lose them, and go.
    pub(in crate::play::server) fn step_law(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.law;
        if context.world.remove_resource::<Seek>().is_some()
            && let Some((peer, player)) = self.players.iter_mut().next()
        {
            let peer = *peer;
            let raised = player.attention.offend(rules.sought_at, &rules);
            self.answers(peer, raised, context);
        }
        if let Some(LookFrom(eyes)) = context.world.remove_resource()
            && let Some(player) = self.players.values().next()
        {
            let sees = self.sees(eyes, player, context.ports.physics.as_ref());
            context.world.insert_resource(SeenFrom(sees));
        }
        self.reinforce(context);
        self.town.room_places = PLACES_A_TICK;
        // Those who are done, and those whose player has gone.
        let mut officers = std::mem::take(&mut self.town.officers);
        let mut taken_in = Vec::new();
        let mut free = Vec::new();
        officers.retain_mut(|officer| {
            if self.holds_fast(officer, dt, context.world) {
                (officer.stays_s, officer.takes_in) = (None, false);
                officer.shaken_s = rules.shaken_off_s.max(0.0);
                free.push(officer.peer);
            }
            let is_over = if let Some(stays_s) = &mut officer.stays_s {
                *stays_s -= dt;
                *stays_s <= 0.0
            } else {
                false
            };
            let is_there = self.players.contains_key(&officer.peer);
            if is_over && officer.takes_in && is_there {
                taken_in.push(officer.peer);
            }
            if is_over || !is_there {
                self.officer_goes(officer, context.world);
            }
            is_there && !is_over
        });
        for peer in free {
            self.has_broken_free(peer, context);
        }
        for peer in taken_in {
            self.lets_go_at_station(peer, context);
        }
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        self.town.last_seen.retain(|peer, _| peers.contains(peer));
        let sought = &self.town.last_seen;
        let looked = &mut self.town.rooms_looked;
        looked.retain(|peer, _| sought.contains_key(peer));
        let is_night = !peers.is_empty() && self.is_dark(context);
        for peer in peers {
            self.search_for(peer, is_night, &mut officers, dt, context);
        }
        self.town.officers = officers;
        self.step_helicopters(dt, context);
        let watch = &mut self.town.law_watch;
        let officers = &self.town.officers;
        watch.cars = officers
            .iter()
            .filter_map(|officer| Some(self.traffic.responder(officer.car?)?.place))
            .collect();
        watch.officers = officers.iter().map(|officer| officer.place).collect();
        watch.helicopters = self.town.eyes.iter().map(|eye| eye.place).collect();
        watch.is_seen = officers.iter().any(|officer| officer.sees);
        if self
            .town
            .watch_ticks
            .is_multiple_of(super::knock::WATCH_EVERY_TICKS)
        {
            context.world.insert_resource(self.town.law_watch.clone());
        }
    }

    /// One tick of the search for a player by the officers who are after them.
    fn search_for(
        &mut self,
        peer: PeerId,
        is_night: bool,
        officers: &mut Vec<Officer>,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.town.law;
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let speed_m_s = f64::from(player.speed_m_s.abs());
        let now = (player.place, player.is_in_car().then_some(speed_m_s));
        let within_m = self.seen_within_m(player, is_night);
        let is_after = |officer: &Officer| officer.peer == peer && officer.stays_s.is_none();
        let physics = context.ports.physics.as_ref();
        let mut is_seen = self
            .town
            .eyes
            .iter()
            .any(|eye| eye.peer == peer && eye.sees);
        for officer in officers.iter_mut().filter(|officer| is_after(officer)) {
            // Looked again by turns: a wall does not come and go within a moment.
            let turn = context.clock.tick().0 + officer.set_out_m.to_bits();
            if turn.is_multiple_of(SEES_EVERY_TICKS) {
                officer.sees = apart(officer.place, now.0).0 <= within_m
                    && (!officer.rooms.is_in || faces(officer.place, officer.heading_rad, now.0))
                    && self.sees(officer.eyes(), player, physics);
                if officer.sees && apart(officer.place, now.0).0 < SHOUTS_WITHIN_M {
                    officer.shouts(context.clock.simulated_seconds(), &mut self.noise);
                }
            }
            is_seen |= officer.sees;
        }
        let is_heard = !is_seen
            && officers
                .iter()
                .any(|officer| is_after(officer) && self.hears_steps(officer, peer));
        if is_seen || is_heard {
            self.town.last_seen.insert(peer, now.0);
        }
        if is_heard {
            let after = officers.iter_mut().filter(|officer| is_after(officer));
            after.for_each(Officer::looks_anew);
        }
        self.notes_looked(peer, officers, is_seen || is_heard);
        let mut nearest: Option<(f64, usize)> = None;
        let mut is_there = false;
        for (index, officer) in officers.iter_mut().enumerate() {
            if !is_after(officer) {
                continue;
            }
            let apart_m = self.officer_comes(officer, now, dt, context);
            is_there |= officer.looks.is_there;
            if nearest.is_none_or(|(least_m, _)| apart_m < least_m) {
                nearest = Some((apart_m, index));
            }
        }
        let search = nearest.map(|(apart_m, _)| Search {
            apart_m,
            is_seen,
            is_there,
        });
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let end = player.attention.pass(dt, search, &rules);
        let (Some(end), Some((apart_m, index))) = (end, nearest) else {
            return;
        };
        match end {
            SearchEnd::Stopped {
                penalty_cents,
                worst,
                to_station,
            } => {
                if let Some(officer) = officers.get_mut(index) {
                    self.is_stopped(officer, (penalty_cents, worst, to_station), context);
                }
            }
            SearchEnd::Lost => {
                self.town.law_watch.lost += 1;
                let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
                player.said = Some(("The police have lost you.".to_owned(), until_s));
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("the police lost a player, the nearest {apart_m:.0} m away"),
                );
            }
        }
        self.town.last_seen.remove(&peer);
        officers.retain(|officer| {
            let goes = is_after(officer);
            if goes {
                self.officer_goes(officer, context.world);
            }
            !goes
        });
    }
}
