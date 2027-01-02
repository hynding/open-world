//! People knocked down by cars, getting up, and the people who run.
//!
//! A car that reaches someone on the street knocks them down. They are
//! thrown the way the car was going, lie where they come to rest, get
//! up and walk back to where they were going. Nobody is killed. The
//! people near enough to see it run, and whoever was driving is fined.
//! All of it is in the `conflict` rules and can be switched off.

use super::{Person, Town, apart, offset};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::ragdoll::{Fall, Falling, Ragdoll};
use crate::play::server::struck::{HURTS_MOST, HURTS_MOST_M_S, Knocked, Oncoming};
use ow_agents::{Composure, ConflictRules, Deed, Thrown};
use ow_bodies::{BodyPlan, RagdollRules, Region};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DQuat, DVec3, SeededRng, Transform, hypot};
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::Appearance;

/// How slow a vehicle has to be for those who go along with its driver to keep clear of it, in
/// metres per second.
const KEEPS_CLEAR_BELOW_M_S: f64 = 5.0;
/// How many people are looked at, at most, for one whom an ambulance can reach.
const TRIES_TO_FALL_ILL: usize = 6;

/// How far off the ground someone lying down is drawn, in metres: half
/// the depth of a body.
const LYING_LIFT_M: f64 = 0.2;
/// How much faster the head of someone pushed goes than their feet, as a
/// share of the push.
pub(in crate::play::server) const PUSHED_HIGH: f32 = 1.4;
/// How fast someone goes over when the ground moves under them, in metres
/// per second.
const STUMBLE_M_S: f32 = 0.9;
/// How near where they were going someone walking back must come to
/// carry on as before, in metres.
const BACK_WITHIN_M: f64 = 0.3;
/// How long a driver is told what they did, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// How often the watch kept for checks and tools is brought up to
/// date, in ticks.
pub(super) const WATCH_EVERY_TICKS: u64 = 30;

/// What has happened to the people of a session, kept as a resource of
/// the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConflictWatch {
    /// How many times someone has been knocked down in this session.
    pub knocked: u32,
    /// How many people are on the ground or getting up now.
    pub down: usize,
    /// How many people are running from something now.
    pub fleeing: usize,
    /// How many people are out on the streets.
    pub people: usize,
    /// What drivers have been fined in this session, in cents.
    pub fines_cents: i64,
    /// Where the people on their feet are.
    pub standing: Vec<Geodetic>,
    /// Where the people on the ground or getting up are.
    pub lying: Vec<Geodetic>,
    /// How far the last person to come to rest was thrown, in metres.
    pub last_thrown_m: f64,
}

impl Person {
    /// Where they are in their road's frame: metres east and north.
    pub(super) fn local(&self) -> (f64, f64) {
        let local = self.frame.to_local(self.place.to_ecef());
        (local.x, -local.z)
    }

    /// Draws them where they are: upright, or flat on their back.
    pub(super) fn draw(&self, world: &mut World) {
        if self.ragdoll.is_some() {
            // Every part of them is drawn by itself.
            return;
        }
        let Some(transform) = world.get_mut::<Transform>(self.entity) else {
            return;
        };
        if self.composure.is_flat() || self.lies_in_bed() {
            let mut place = self.place;
            place.height_m += LYING_LIFT_M;
            let upright = PlayServer::person_transform(place, self.heading_rad);
            let back = DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2).as_quat();
            *transform = upright.with_rotation(upright.rotation * back);
        } else {
            *transform = PlayServer::person_transform(self.place, self.heading_rad);
        }
    }
}

/// What letting people fall limp takes.
pub(in crate::play::server) struct Limp<'a> {
    pub(in crate::play::server) plan: BodyPlan,
    pub(in crate::play::server) rules: RagdollRules,
    /// How many more may fall limp now.
    pub(in crate::play::server) room: usize,
    /// The height of the sea's surface, in metres above the ellipsoid.
    pub(in crate::play::server) sea_m: f64,
    /// The pull of gravity in metres per second squared.
    pub(in crate::play::server) gravity_m_s2: f64,
    pub(in crate::play::server) physics: &'a mut dyn PhysicsPort,
}

/// How someone falls when the ground moves under them: slowly over, to a
/// side that follows from who they are.
pub(in crate::play::server) fn stumble(frame: &LocalFrame, facing_rad: f64, who: u64) -> Fall {
    let aside = facing_rad + (who % 8) as f64 * std::f64::consts::FRAC_PI_4;
    Fall {
        velocity: frame
            .direction_to_world(DVec3::new(aside.sin(), 0.0, -aside.cos()))
            .as_vec3()
            * STUMBLE_M_S,
        topple: PUSHED_HIGH,
        facing_rad,
    }
}

impl Person {
    /// Has them fall where they stand, once they have been knocked over.
    pub(super) fn stumbles(&mut self, world: &mut World) {
        self.fall = Some(stumble(&self.frame, self.heading_rad, self.id));
        self.draw(world);
    }
}

impl Person {
    /// Lets them fall limb by limb, if there is room for one more and the
    /// physics can. Otherwise they go down stiff.
    fn go_limp(&mut self, fall: &Fall, limp: &mut Limp<'_>, world: &mut World) {
        if limp.room == 0 || self.ragdoll.is_some() || !self.composure.is_flat() {
            return;
        }
        let Some(Appearance::Figure { color, .. }) = world.get::<Appearance>(self.entity) else {
            return;
        };
        let who = Falling {
            plan: &limp.plan,
            entity: self.entity,
            color: *color,
            person: true,
            feet: PlayServer::person_transform(self.place, fall.facing_rad),
            velocity: fall.velocity,
            topple: fall.topple,
        };
        self.ragdoll = Ragdoll::start(&who, &limp.rules, limp.physics, world);
        if self.ragdoll.is_some() {
            limp.room -= 1;
            self.thrown = None;
        }
    }

    /// One tick of tumbling, lying limp and getting up. Returns how far
    /// they were thrown in the tick they come to rest, in metres.
    fn step_limp(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
        rules: &ConflictRules,
        limp: &mut Limp<'_>,
    ) -> Option<f64> {
        let ragdoll = self.ragdoll.as_mut()?;
        let under = ground.surface_m(
            self.place.latitude_rad,
            self.place.longitude_rad,
            self.place.height_m,
        );
        if self.composure.is_flat() {
            let water = under
                .filter(|under| *under < limp.sea_m)
                .map(|_| (limp.sea_m, limp.gravity_m_s2));
            let landed = ragdoll.step(dt, under, water, &limp.rules, limp.physics, world);
            self.place = ragdoll.place();
            return landed;
        }
        ragdoll.gather(limp.physics);
        if let Some(under) = under {
            self.place.height_m = under;
        }
        let feet = PlayServer::person_transform(self.place, self.heading_rad);
        if let Some(share) = self.composure.risen_share(rules) {
            ragdoll.show_rising(share, &feet, world);
        } else if let Some(ragdoll) = self.ragdoll.take() {
            ragdoll.end(limp.physics, world);
            self.draw(world);
        }
        None
    }

    /// Takes everything that is drawn of them, and any solid of theirs, out
    /// of the world.
    pub(super) fn vanish(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        if let Some(ragdoll) = self.ragdoll.take() {
            ragdoll.end(physics, world);
        }
        for thing in self.things().collect::<Vec<_>>() {
            world.despawn(thing);
        }
        world.despawn(self.entity);
    }
}

impl Person {
    /// Has them face away from a place along their road. Returns whether they turned.
    pub(super) fn runs_away_from(&mut self, at: Geodetic) -> bool {
        // Whichever way along the road leads away.
        let Some((_, facing)) = self.walker.place(&self.line) else {
            return false;
        };
        // Someone in the middle of the road runs on across it.
        if self.crossing.is_some_and(|crossing| crossing.walking) {
            return false;
        }
        self.crossing = None;
        let trouble = self.frame.to_local(at.to_ecef());
        let (east, north) = self.local();
        let away = (east - trouble.x, north + trouble.z);
        let turns = away.0 * facing.sin() + away.1 * facing.cos() < 0.0;
        if turns {
            self.walker.turn_back();
        }
        turns
    }
}

impl Town {
    /// Has everybody who walks towards a place within `within_m` metres of it turn round.
    /// Returns how many did.
    pub(in crate::play::server) fn shun(&mut self, at: Geodetic, within_m: f64) -> u32 {
        let mut turned = 0;
        for person in &mut self.people {
            let is_near = apart(person.place, at).0 < within_m;
            if is_near && person.is_free() && person.crossing.is_none() {
                turned += u32::from(person.runs_away_from(at));
            }
        }
        turned
    }

    /// Has somebody run away from a place.
    pub(super) fn runs_from(&mut self, id: u64, at: Geodetic) {
        for person in self.people.iter_mut().filter(|person| person.id == id) {
            person.runs_away_from(at);
        }
    }

    /// Notes that a driver was fined so many cents.
    pub(in crate::play::server) fn fined(&mut self, cents: i64) {
        self.fines_cents += cents;
    }

    /// How many people lie limp or are getting up from it.
    pub(in crate::play::server) fn limp_count(&self) -> usize {
        self.people
            .iter()
            .filter(|person| person.ragdoll.is_some())
            .count()
    }

    /// Knocks down whoever a vehicle has reached. Cars in traffic do not
    /// touch the people on the pavements beside them.
    fn knock(&mut self, vehicles: &[Oncoming], dt: f64, rules: &ConflictRules) -> Vec<Knocked> {
        let mut knocked = Vec::new();
        for vehicle in vehicles.iter().filter(|vehicle| !vehicle.in_traffic) {
            let speed_m_s = vehicle.speed_m_s();
            for person in &mut self.people {
                // Whoever is about to get in keeps clear of a car that moves off without them.
                let is_awaited = speed_m_s < KEEPS_CLEAR_BELOW_M_S
                    && vehicle.by.is_some_and(|by| person.is_with(by));
                if is_awaited
                    || vehicle.by.is_some_and(|by| person.is_hidden_from(by))
                    || !person.composure.can_be_knocked()
                    || !vehicle.strikes(person.place.to_ecef(), dt)
                    || !person.composure.knock(speed_m_s, rules)
                {
                    continue;
                }
                let moving = person.frame.direction_to_local(vehicle.velocity.as_dvec3());
                let (east, north) = person.local();
                person.thrown = Some(Thrown::new(
                    (east, north, person.place.height_m),
                    (moving.x, -moving.z, 0.0),
                    rules,
                ));
                person.fall = Some(vehicle.throws(person.place, person.heading_rad, rules));
                let hurt = (speed_m_s / HURTS_MOST_M_S).clamp(0.0, 1.0) * HURTS_MOST;
                person.fighter.injuries.harm(Region::Legs, hurt);
                // They land facing the way they were thrown.
                person.heading_rad = moving.x.atan2(-moving.z);
                knocked.push(Knocked {
                    by: vehicle.by,
                    id: Some(person.id),
                    name: vehicle.name,
                    at: person.place,
                    speed_m_s,
                });
            }
        }
        knocked
    }

    /// Sets the people within `within_m` metres of `at` running away
    /// from it along their roads. Returns how many started to run.
    pub(in crate::play::server) fn frighten(&mut self, at: Geodetic, within_m: f64) -> usize {
        let rules = self.conflict;
        let mut ran = 0;
        for person in &mut self.people {
            // Whoever is along stays by whom they go with.
            if apart(at, person.place).0 > within_m || person.hired.is_some() {
                continue;
            }
            let started = person.composure.frighten(&rules);
            if !person.composure.is_fleeing() {
                continue;
            }
            ran += usize::from(started);
            person.runs_away_from(at);
        }
        ran
    }

    /// The ground moved under everyone: those on their feet fall when
    /// `fall` is set, or else run for `run_seconds` when `run` is.
    /// Returns how many fell and how many ran.
    pub(in crate::play::server) fn shaken(
        &mut self,
        fall: bool,
        run: bool,
        run_seconds: f64,
        world: &mut World,
    ) -> (usize, usize) {
        let rules = self.conflict;
        let (mut fell, mut ran) = (0, 0);
        for person in &mut self.people {
            if fall && person.composure.fall(&rules) {
                fell += 1;
                person.fall = Some(stumble(&person.frame, person.heading_rad, person.id));
                person.draw(world);
            } else if run && person.composure.startle(run_seconds) {
                ran += 1;
            }
        }
        (fell, ran)
    }

    /// Has somebody on their feet within `within_m` metres of a place, where
    /// help `can_reach` them, go down
    /// and stay down until they feel better. Returns their number and where
    /// they are, or nothing when there is nobody about.
    pub(in crate::play::server) fn fall_ill(
        &mut self,
        near: Geodetic,
        within_m: f64,
        can_reach: impl Fn(Geodetic) -> bool,
        rng: &mut SeededRng,
    ) -> Option<(u64, Geodetic)> {
        let rules = self.conflict;
        let mut able: Vec<usize> = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, person)| {
                person.composure == Composure::Calm
                    && person.composure.can_be_knocked()
                    && person.hired.is_none()
                    && person.crossing.is_none()
                    && person.at_stop.is_none()
                    && person.music.is_none()
                    && !person.sits()
                    && apart(near, person.place).0 <= within_m
            })
            .map(|(index, _)| index)
            .collect();
        let index = (0..TRIES_TO_FALL_ILL).find_map(|_| {
            let drawn = rng.index(able.len().max(1));
            let index = (drawn < able.len()).then(|| able.swap_remove(drawn))?;
            can_reach(self.people.get(index)?.place).then_some(index)
        })?;
        let person = self.people.get_mut(index)?;
        if !person.composure.fall(&rules) {
            return None;
        }
        person.is_ill = true;
        person.fall = Some(stumble(&person.frame, person.heading_rad, person.id));
        Some((person.id, person.place))
    }

    /// Has somebody who has just been knocked down stay down until they feel better. Returns
    /// whether they lie there.
    pub(in crate::play::server) fn lies_hurt(&mut self, id: u64) -> bool {
        let mut people = self.people.iter_mut();
        let person = people.find(|person| person.id == id && person.composure.is_down());
        // Whoever has a part to play is up again as soon as before.
        let person = person.filter(|person| person.hired.is_none() && !person.stays_in_part());
        if let Some(person) = person {
            person.is_ill = true;
            return true;
        }
        false
    }

    /// Where somebody taken ill lies, while they do.
    pub(in crate::play::server) fn lies_ill(&self, who: u64) -> Option<Geodetic> {
        self.people
            .iter()
            .find(|person| person.id == who && person.is_ill)
            .map(|person| person.place)
    }

    /// Has somebody who was taken ill be well, so that they get up.
    pub(in crate::play::server) fn feels_better(&mut self, who: u64) {
        for person in self.people.iter_mut().filter(|person| person.id == who) {
            person.is_ill = false;
        }
    }

    /// Moves the people who are down, getting up or walking back.
    /// Returns how far each person who came to rest in this step was
    /// thrown, in metres.
    fn step_knocked(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
        rules: &ConflictRules,
        limp: &mut Limp<'_>,
    ) -> Vec<f64> {
        let mut landed = Vec::new();
        for person in &mut self.people {
            if let Some(fall) = person.fall.take() {
                person.go_limp(&fall, limp, world);
            }
            let before = person.composure;
            let tumbles = person
                .ragdoll
                .as_ref()
                .is_some_and(|ragdoll| !ragdoll.is_still());
            // Nobody gets up before they have come to rest.
            // Nor before they are well.
            if !(person.is_ill && person.composure.is_flat())
                && !(tumbles && person.composure.is_about_to_rise(dt))
            {
                person.composure.pass(dt, rules);
            }
            if person.ragdoll.is_some() {
                landed.extend(person.step_limp(dt, ground, world, rules, limp));
            } else if let Some(mut thrown) = person.thrown {
                let under = ground
                    .surface_m(
                        person.place.latitude_rad,
                        person.place.longitude_rad,
                        person.place.height_m,
                    )
                    .unwrap_or(person.place.height_m);
                let still = thrown.step(dt, under, rules);
                person.place = offset(&person.frame, thrown.at.0, thrown.at.1, thrown.at.2);
                person.thrown = (!still).then_some(thrown);
                if still {
                    landed.push(hypot(
                        thrown.at.0 - thrown.from.0,
                        thrown.at.1 - thrown.from.1,
                    ));
                }
                person.draw(world);
            } else if person.composure == Composure::Returning && person.is_indoors() {
                // They go on from where they are, and out by the door.
                person.composure = Composure::Calm;
                person.draw(world);
            } else if person.composure == Composure::Returning {
                // Straight back to their place beside the road.
                let Some((target, heading)) = person.walker.place(&person.line) else {
                    person.composure = Composure::Calm;
                    continue;
                };
                let (east, north) = person.local();
                let (to_east, to_north) = (target.0 - east, target.1 - north);
                let left = hypot(to_east, to_north);
                let pace = person.fighter.pace(&self.strike);
                let step = person.walker.speed_m_s.max(0.1) * pace * dt;
                if left <= BACK_WITHIN_M.max(step) {
                    person.composure = Composure::Calm;
                    person.heading_rad = heading;
                } else {
                    let (east, north) =
                        (east + to_east / left * step, north + to_north / left * step);
                    let mut place = offset(&person.frame, east, north, person.place.height_m);
                    if let Some(height) =
                        ground.surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
                    {
                        place.height_m = height;
                    }
                    person.place = place;
                    person.heading_rad = to_east.atan2(to_north);
                }
                person.draw(world);
            } else if before != person.composure {
                // Got up, or lay down without being thrown.
                person.draw(world);
            }
        }
        landed
    }

    /// Where the people are who are not on the ground.
    pub(in crate::play::server) fn on_their_feet(&self) -> Vec<Geodetic> {
        self.people
            .iter()
            .filter(|person| !person.composure.is_down())
            .map(|person| person.place)
            .collect()
    }

    /// What has happened to the people, for checks and tools.
    fn conflict_watch(&self) -> ConflictWatch {
        ConflictWatch {
            knocked: self.knocked,
            down: self.people.iter().filter(|p| p.composure.is_down()).count(),
            fleeing: self
                .people
                .iter()
                .filter(|p| p.composure.is_fleeing())
                .count(),
            people: self.people.len(),
            fines_cents: self.fines_cents,
            standing: self.on_their_feet(),
            lying: self
                .people
                .iter()
                .filter(|person| person.composure.is_down())
                .map(|person| person.place)
                .collect(),
            last_thrown_m: self.last_thrown_m,
        }
    }
}

impl PlayServer {
    /// One tick of people being knocked down, lying, getting up and
    /// running.
    pub(in crate::play::server) fn step_knocks(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.town.conflict;
        let mut vehicles = self.oncoming(context.ports.physics.as_ref());
        vehicles.extend(self.blasts.take_pushes());
        let mut knocked = self.town.knock(&vehicles, dt, &rules);
        knocked.extend(self.knock_players(&vehicles, dt));
        let now = context.clock.simulated_seconds();
        for blow in knocked {
            self.town.knocked += 1;
            let ran = self.town.frighten(blow.at, rules.flee_within_m);
            let fine_cents = (rules.fine_dollars.max(0.0) * 100.0).round() as i64;
            let peer = blow.by;
            if let (Some(peer), Some(id)) = (peer, blow.id) {
                self.note_deed(peer, id, Deed::Harmed);
            }
            let is_hurt = blow
                .id
                .is_some_and(|id| self.run_down(id, blow.at, blow.speed_m_s));
            let follows = match peer {
                Some(peer) => self.offend(peer, ow_agents::Offence::KnockDown, context),
                None => "",
            };
            let driver = peer.and_then(|peer| self.players.get_mut(&peer));
            let fined = if let (Some(player), true) = (driver, fine_cents > 0) {
                // A fine is owed whether or not it can be paid.
                player.inventory.money_cents -= fine_cents;
                player.said = Some((
                    format!(
                        "You knocked someone down{}. Fine: {}.{follows}",
                        if is_hurt { ", and they are hurt" } else { "" },
                        money_text(fine_cents)
                    ),
                    now + TOLD_FOR_S,
                ));
                self.town.fines_cents += fine_cents;
                format!("; the driver was fined {}", money_text(fine_cents))
            } else {
                String::new()
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{} at {:.0} m/s knocked someone down; {ran} people ran{fined}; \
                     {} knocked down in this session{}",
                    blow.name,
                    blow.speed_m_s,
                    self.town.knocked,
                    if is_hurt {
                        "; they are hurt, and an ambulance has been called"
                    } else {
                        ""
                    }
                ),
            );
        }
        let room = (self.ragdoll_rules.most.max(0.0) as usize).saturating_sub(self.limp_count());
        let mut limp = Limp {
            plan: self.person_plan(),
            rules: self.ragdoll_rules,
            room,
            sea_m: self.config.ocean.level_m(),
            gravity_m_s2: self.gear.nature.gravity_m_s2,
            physics: context.ports.physics.as_mut(),
        };
        let landed = self
            .town
            .step_knocked(dt, &self.ground, context.world, &rules, &mut limp);
        for thrown_m in landed {
            self.town.last_thrown_m = thrown_m;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("someone knocked down came to rest {thrown_m:.0} m on"),
            );
        }
        self.town.watch_ticks += 1;
        if self.town.watch_ticks.is_multiple_of(WATCH_EVERY_TICKS) {
            context.world.insert_resource(self.town.conflict_watch());
        }
    }
}
