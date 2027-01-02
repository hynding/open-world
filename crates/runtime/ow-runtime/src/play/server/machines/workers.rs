//! Townspeople who work machines by day: the cranes over building sites and the forklifts of a
//! works yard. They lift real loads by the same means as a player, leave them about where they
//! were, and step aside when a player takes the controls.

use super::loads::{Hand, Load, Lying};
use crate::play::server::PlayServer;
use crate::play::server::aboard::posed;
use crate::seats::{aboard, machine_seat};
use crate::{ServerContext, spawn_replicated};
use ow_character::heading_vector;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot, wrap_angle};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::{Appearance, NetId, StandIn};
use ow_vehicles::{MachineControls, MachineKind, holds_at};
use std::collections::BTreeMap;

/// How near somebody has to be for a machine to be worked, and how far all have gone when its
/// worker goes, in metres.
const NEAR_M: f64 = 240.0;
const FAR_M: f64 = 330.0;
/// A worker does not come or go before the eyes of somebody nearer than this, in metres.
const UNSEEN_M: f64 = 110.0;
/// How often it is looked who is to be there, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// The day nobody works, counted from a Thursday.
const SUNDAY: u8 = 3;
/// What they wear, as linear red, green, blue and alpha.
const OVERALLS: [f32; 4] = [0.85, 0.24, 0.01, 1.0];
/// How far aside they step for a player, in metres, and how long the machine has stood unused
/// when they are back at it, in seconds.
const ASIDE_M: f64 = 1.9;
const BACK_AFTER_S: f64 = 12.0;
/// How far the machine may have gone for that, in metres.
const BACK_WITHIN_M: f64 = 3.0;
/// No part of their work takes longer than this, in seconds: something is in the way.
const GIVES_UP_S: f64 = 45.0;
/// How long they rest from one load to the next, in seconds.
const RESTS_S: f64 = 14.0;
/// Somebody this near the way of a forklift stops it, in metres.
const WAITS_WITHIN_M: f64 = 2.6;
/// A crane lifts what lies on the floors of its building, not what stands about on the street:
/// this far over its foot at least, in metres.
const ON_A_FLOOR_M: f64 = 2.5;
/// How far the arm of a tower crane reaches, least and most, in metres.
const ARM_M: (f64, f64) = (3.5, 27.0);
/// How far over a load the hook goes across, and how high a load is lifted, in metres.
const ACROSS_M: f64 = 5.0;
/// How far a load is swung and back again, in radians.
const SWINGS_RAD: f64 = 1.1;
/// How long what hangs on a hook is left to come to rest, in seconds.
const STEADIES_S: f64 = 4.0;
/// How high a forklift carries, and how far it takes a load each time, in metres.
const CARRIES_UP_M: f64 = 0.45;
const TAKES_M: f64 = 3.0;
/// How far ahead a forklift looks for a load and how far off its line that may be, in metres.
const LOOKS_AHEAD_M: f64 = 9.0;
const OFF_LINE_M: f64 = 0.3;
/// How hard the forward control is pressed for a slow drive.
const SLOWLY: f64 = 0.3;

/// What a worker is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Doing {
    /// Nothing, for a while.
    Rests,
    /// Going to a load: the upper side of it in the world.
    Goes(DVec3),
    /// Lowering the hook on it.
    Lowers(DVec3),
    /// Lifting it; where it lay is the angle of the arm or how far along its way the forklift
    /// was, and how long the line was.
    Lifts(f64, f64),
    /// Taking it away.
    Takes(f64, f64),
    /// Letting it hang.
    Shows(f64, f64),
    /// Bringing it back to there.
    Brings(f64, f64),
    /// Setting it down.
    Sets(f64, f64),
    /// Going clear of it.
    Leaves,
}

/// Somebody who works a machine.
pub(super) struct Worker {
    entity: Entity,
    doing: Doing,
    /// How long they have been at that, in seconds.
    since_s: f64,
    /// Where the machine was at first.
    home: DVec3,
    /// Where they stand while a player has their machine, if one has, and how long nobody has
    /// been at it since, in seconds.
    aside: Option<(Geodetic, f64)>,
    /// How many loads they have moved.
    moved: u32,
}

/// The workers, by their machines, and the machines that have been near a player before.
pub(super) type Workers = BTreeMap<NetId, Option<Worker>>;

/// What is asked of a machine, and what its worker does next if that is over.
type Turn = (MachineControls, Option<Doing>);

/// How the arm of a crane is turned to a place and how far out that is, in its own axes.
fn polar(local: DVec3) -> (f64, f64) {
    (local.x.atan2(-local.z), hypot(local.x, local.z))
}

/// Controls that bring the arm of a crane to an angle and its trolley to a distance, and
/// whether both are there.
fn towards(hand: &Hand, angle_rad: f64, out_m: f64) -> (MachineControls, bool) {
    let joints = &hand.machine.joints;
    let (turn, out) = (wrap_angle(angle_rad - joints[0]), out_m - joints[1]);
    let controls = MachineControls {
        right: (turn * 2.5).clamp(-1.0, 1.0),
        forward: (out * 0.8).clamp(-1.0, 1.0),
        ..MachineControls::default()
    };
    (controls, turn.abs() < 0.015 && out.abs() < 0.25)
}

/// Controls that make the line of a crane so long, and whether it is.
fn line_to(hand: &Hand, long_m: f64) -> (f64, bool) {
    let off = hand.machine.joints[2].abs() - long_m;
    ((off * 0.9).clamp(-1.0, 1.0), off.abs() < 0.12)
}

/// The least share of people the weather lets out of doors in which there is work.
const WORKS_IN_SHARE: f64 = 0.4;

impl PlayServer {
    /// Whether people are at work on building sites and in yards now, where the weather lets
    /// them.
    fn is_working_time(&self, seconds: f64) -> bool {
        let rules = &self.gear.machine;
        let local_hours = self.local_hours(seconds);
        let weekday = (local_hours / 24.0).floor().rem_euclid(7.0) as u8;
        rules.workers >= 0.5
            && weekday != SUNDAY
            && (rules.works_from_hour..rules.works_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
    }

    /// One tick of everybody who works a machine.
    pub(super) fn step_workers(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            self.look_for_workers(context);
        }
        let mut workers = std::mem::take(&mut self.machines.workers);
        self.machines.asked.clear();
        for (id, worker) in &mut workers {
            let Some(worker) = worker else { continue };
            let index = self.crafts.iter().position(|unit| unit.net_id == *id);
            let Some((index, hand)) = index.and_then(|at| Some((at, self.hand(at, context)?)))
            else {
                continue;
            };
            worker.since_s += dt;
            let is_taken = self.crafts.get(index).is_some_and(|it| it.rider.is_some());
            if is_taken || worker.aside.is_some() {
                self.step_aside(worker, &hand, is_taken, dt);
            } else {
                let controls = self.work_on(worker, &hand, context);
                self.machines.asked.insert(*id, controls);
            }
            self.show_worker(worker, &hand, context);
        }
        self.machines.workers = workers;
    }

    /// Calls workers to the machines near players, and lets them go home.
    fn look_for_workers(&mut self, context: &mut ServerContext<'_>) {
        let works = self.is_working_time(context.clock.simulated_seconds());
        let watchers = self.watchers();
        let nearest_m = |at: DVec3| {
            let far = watchers.iter().map(|watcher| watcher.distance(at));
            far.fold(f64::INFINITY, f64::min)
        };
        let skies = self.skies();
        let works_at = |at: DVec3| works && skies.at(at).outdoor_share() >= WORKS_IN_SHARE;
        let there: BTreeMap<NetId, (MachineKind, DVec3, bool)> = (self.crafts.iter())
            .filter_map(|unit| {
                let kind = unit.craft.machine()?.machine.kind;
                let is_theirs = match kind {
                    MachineKind::TowerCrane => self.is_over_a_site(unit.net_id),
                    MachineKind::Forklift => self.yards.owns(unit.net_id),
                    _ => false,
                };
                let is_free = unit.rider.is_none();
                is_theirs.then(|| (unit.net_id, (kind, unit.place.to_ecef(), is_free)))
            })
            .collect();
        let mut workers = std::mem::take(&mut self.machines.workers);
        workers.retain(|id, worker| {
            let at = there.get(id).map(|(_, at, _)| *at);
            let far_m = at.map_or(f64::INFINITY, nearest_m);
            let is_idle = |worker: &Worker| matches!(worker.doing, Doing::Rests);
            let works = at.is_some_and(works_at);
            let goes =
                far_m > FAR_M || !works && far_m > UNSEEN_M && worker.as_ref().is_some_and(is_idle);
            if goes && let Some(worker) = worker.take() {
                context.world.despawn(worker.entity);
            }
            far_m <= FAR_M
        });
        for (id, (_, at, is_free)) in there {
            let far_m = nearest_m(at);
            let met = workers.get(&id);
            if far_m > NEAR_M || met.is_some_and(Option::is_some) {
                continue;
            }
            let comes = works_at(at) && is_free && (met.is_none() || far_m > UNSEEN_M);
            let worker = comes.then(|| {
                let transform = Self::person_transform(Geodetic::from_ecef(at), 0.0);
                let look = self.worker_look(StandIn::Person);
                Worker {
                    entity: spawn_replicated(context.world, transform, look).0,
                    doing: Doing::Rests,
                    since_s: RESTS_S * 0.7,
                    home: at,
                    aside: None,
                    moved: 0,
                }
            });
            workers.insert(id, worker);
        }
        self.machines.workers = workers;
    }

    fn worker_look(&self, pose: StandIn) -> Appearance {
        let mut look = posed(self.person_appearance(), pose);
        if let Appearance::Figure { color, .. } = &mut look {
            *color = OVERALLS;
        }
        look
    }

    /// Has a worker stand by while a player has their machine, and go back to it afterwards.
    fn step_aside(&self, worker: &mut Worker, hand: &Hand, is_taken: bool, dt: f64) {
        let at = hand.at.translation;
        let Some((stands, unused_s)) = &mut worker.aside else {
            let frame = LocalFrame::at(Geodetic::from_ecef(at));
            let right = hand.machine.heading_rad + std::f64::consts::FRAC_PI_2;
            let behind = -heading_vector(hand.machine.heading_rad) * ASIDE_M * 0.7;
            let out = heading_vector(right) * ASIDE_M + behind;
            let mut stands = Geodetic::from_ecef(frame.to_world(out));
            stands.height_m = self
                .ground
                .height_m(stands.latitude_rad, stands.longitude_rad)
                .filter(|_| !hand.machine.kind.is_crane())
                .unwrap_or(Geodetic::from_ecef(at).height_m);
            worker.aside = Some((stands, 0.0));
            (worker.doing, worker.since_s) = (Doing::Rests, 0.0);
            return;
        };
        *unused_s = if is_taken { 0.0 } else { *unused_s + dt };
        let is_near = at.distance(stands.to_ecef()) < ASIDE_M + BACK_WITHIN_M;
        if *unused_s > BACK_AFTER_S && is_near && self.machines.held_by(hand.id).is_none() {
            worker.aside = None;
            (worker.doing, worker.since_s, worker.home) = (Doing::Rests, 0.0, at);
        }
    }

    /// Draws a worker at the controls, or beside them.
    fn show_worker(&self, worker: &Worker, hand: &Hand, context: &mut ServerContext<'_>) {
        let (at, pose) = match worker.aside {
            Some((stands, _)) => {
                let frame = LocalFrame::at(stands);
                let off = frame.to_local(hand.at.translation);
                let facing_rad = off.x.atan2(-off.z);
                (Self::person_transform(stands, facing_rad), StandIn::Person)
            }
            None => {
                let (on, sits) = machine_seat(hand.machine.kind, &hand.machine.joints);
                let pose = if sits {
                    StandIn::Sitting
                } else {
                    StandIn::Person
                };
                (aboard(&hand.at, &on), pose)
            }
        };
        let _ = context.world.insert(worker.entity, at);
        let look = self.worker_look(pose);
        if context.world.get::<Appearance>(worker.entity) != Some(&look) {
            let _ = context.world.insert(worker.entity, look);
        }
    }

    /// Goes on with what a worker does, and gives what they ask of their machine.
    fn work_on(
        &mut self,
        worker: &mut Worker,
        hand: &Hand,
        context: &mut ServerContext<'_>,
    ) -> MachineControls {
        let holds = self.machines.held_by(hand.id).map(|held| held.body);
        let (controls, next) = if hand.machine.kind.is_crane() {
            self.work_a_crane(worker, hand, holds, context)
        } else {
            self.work_a_forklift(worker, hand, holds, context)
        };
        let gives_up = worker.since_s > GIVES_UP_S && worker.doing != Doing::Rests;
        let next = next.or_else(|| gives_up.then_some(Doing::Rests));
        if let Some(next) = next {
            if gives_up && holds.is_some() && hand.machine.kind.is_crane() {
                // It goes on holding it: nothing is dropped from up there.
                worker.since_s = 0.0;
                return controls;
            }
            worker.moved += u32::from(next == Doing::Leaves);
            (worker.doing, worker.since_s) = (next, 0.0);
        }
        controls
    }

    /// What lies on the floors below a crane that it can lift, in an order that stays.
    fn on_the_floors(&self, physics: &dyn PhysicsPort, hand: &Hand) -> Vec<Lying> {
        let most_kg = self.gear.machine.lifts_kg(hand.machine.kind);
        let middle = hand.at.translation;
        let mut lying = self.lying_near(physics, middle, ARM_M.1 + 10.0);
        lying.retain(|lying| {
            let local = hand.local(lying.middle);
            let is_a_load = matches!(lying.load, Load::Loose(_) | Load::Standing(_));
            is_a_load
                && lying.mass_kg < most_kg
                && local.y > ON_A_FLOOR_M
                && (ARM_M.0..ARM_M.1).contains(&polar(local).1)
        });
        lying.sort_by(|a, b| {
            let (a, b) = (hand.local(a.middle), hand.local(b.middle));
            polar(a).0.total_cmp(&polar(b).0)
        });
        lying
    }

    fn work_a_crane(
        &mut self,
        worker: &Worker,
        hand: &Hand,
        holds: Option<BodyId>,
        context: &mut ServerContext<'_>,
    ) -> Turn {
        let still = MachineControls::default();
        let [turned_rad, out_m, line_m, _] = hand.machine.joints;
        let line_m = line_m.abs();
        let waited = |seconds: f64| worker.since_s > seconds;
        match worker.doing {
            Doing::Rests if waited(RESTS_S) => {
                if holds.is_some() {
                    // A player left it hanging there.
                    return (still, Some(Doing::Sets(turned_rad, f64::INFINITY)));
                }
                let all = self.on_the_floors(context.ports.physics.as_ref(), hand);
                let next = all.get(worker.moved as usize % all.len().max(1));
                let Some(next) = next else {
                    return (still, Some(Doing::Rests));
                };
                let up = LocalFrame::at(Geodetic::from_ecef(next.middle)).up;
                let top = next.middle + up * f64::from(next.half_m.y);
                (still, Some(Doing::Goes(top)))
            }
            Doing::Rests | Doing::Leaves if !waited(2.5) && worker.doing == Doing::Leaves => {
                let controls = MachineControls {
                    raise: 1.0,
                    ..still
                };
                (controls, None)
            }
            Doing::Rests => (still, None),
            Doing::Leaves => (still, Some(Doing::Rests)),
            Doing::Goes(top) => {
                let local = hand.local(top);
                let (angle_rad, far_m) = polar(local);
                let (mut controls, is_there) = towards(hand, angle_rad, far_m);
                let over_m = hand.machine.joints[3] - local.y;
                let (raise, is_high) = line_to(hand, (over_m - ACROSS_M).max(1.5));
                controls.raise = raise;
                let is_over = is_there && is_high;
                (controls, is_over.then_some(Doing::Lowers(top)))
            }
            Doing::Lowers(top) => {
                let local = hand.local(top);
                let (mut controls, _) = towards(hand, polar(local).0, polar(local).1);
                let over_m = hand.machine.joints[3] - local.y;
                let (raise, is_low) = line_to(hand, over_m - 0.4);
                controls.raise = raise * 0.6;
                if !is_low {
                    return (controls, None);
                }
                let Some(lying) = self.at_hook(context.ports.physics.as_ref(), hand) else {
                    return (still, Some(Doing::Leaves));
                };
                let is_fit = lying.mass_kg < self.gear.machine.lifts_kg(hand.machine.kind);
                if !is_fit || self.hang_on_line(hand, &lying, context).is_none() {
                    return (still, Some(Doing::Leaves));
                }
                (still, Some(Doing::Lifts(turned_rad, over_m)))
            }
            // What hung there has gone.
            _ if holds.is_none() => (still, Some(Doing::Leaves)),
            Doing::Lifts(from_rad, long_m) => {
                let (raise, is_up) = line_to(hand, (long_m - ACROSS_M).max(1.5));
                let controls = MachineControls { raise, ..still };
                (controls, is_up.then_some(Doing::Takes(from_rad, long_m)))
            }
            Doing::Takes(from_rad, long_m) => {
                let (controls, is_there) = towards(hand, from_rad + SWINGS_RAD, out_m);
                (controls, is_there.then_some(Doing::Shows(from_rad, long_m)))
            }
            Doing::Shows(from_rad, long_m) => {
                let is_over = waited(STEADIES_S);
                (still, is_over.then_some(Doing::Brings(from_rad, long_m)))
            }
            Doing::Brings(from_rad, long_m) => {
                let (controls, is_there) = towards(hand, from_rad, out_m);
                let is_over = is_there && hand.machine.going[0].abs() < 1e-3;
                (controls, is_over.then_some(Doing::Sets(from_rad, long_m)))
            }
            Doing::Sets(from_rad, long_m) => {
                if !waited(STEADIES_S) {
                    return (towards(hand, from_rad, out_m).0, None);
                }
                // Down until it lies: then it no longer comes down with the line.
                let lies = self.lies_slack(hand, context.ports.physics.as_ref());
                if lies || line_m > long_m + 0.6 {
                    self.set_load_down(hand.id, context);
                    return (still, Some(Doing::Leaves));
                }
                let controls = MachineControls {
                    raise: -0.35,
                    ..still
                };
                (controls, None)
            }
        }
    }

    /// Whether the line of a crane has gone slack, for what hangs there lies on something.
    fn lies_slack(&self, hand: &Hand, physics: &dyn PhysicsPort) -> bool {
        let Some(held) = self.machines.held_by(hand.id) else {
            return false;
        };
        let (Some(from), Ok(state)) = (hand.hangs_from(), physics.body_state(held.body)) else {
            return false;
        };
        let top = state.transform.rotation.as_dquat() * DVec3::Y * f64::from(held.half_m.y);
        let far_m = from.distance(state.transform.translation + top);
        hand.machine.joints[2].abs() - far_m > 0.15
    }

    /// Whether somebody is in the way of a forklift that goes ahead or back.
    fn is_somebody_by(&self, hand: &Hand, ahead: bool) -> bool {
        let long_m = hand.machine.kind.body_m()[2];
        let way = if ahead { -1.0 } else { 1.0 };
        let before = hand.world(DVec3::Z * (way * (long_m * 0.5 + 1.6)));
        self.players
            .values()
            .any(|player| player.place.to_ecef().distance(before) < WAITS_WITHIN_M)
    }

    fn work_a_forklift(
        &mut self,
        worker: &Worker,
        hand: &Hand,
        holds: Option<BodyId>,
        context: &mut ServerContext<'_>,
    ) -> Turn {
        let still = MachineControls::default();
        let physics = context.ports.physics.as_ref();
        let waited = |seconds: f64| worker.since_s > seconds;
        // How far ahead of where it was at first it is.
        let along_m = hand.local(worker.home).z;
        let drive = |to_m: f64| {
            let off = to_m - along_m;
            let is_there = off.abs() < 0.06;
            let forward = (off * 0.5).clamp(-SLOWLY, SLOWLY);
            let forward = if self.is_somebody_by(hand, off > 0.0) {
                0.0
            } else {
                forward
            };
            let controls = MachineControls { forward, ..still };
            (controls, is_there)
        };
        let up_m = hand.machine.joints[0];
        match worker.doing {
            Doing::Rests if waited(RESTS_S) => {
                let Some(forks) = holds_at(hand.machine.kind, &hand.machine.joints) else {
                    return (still, Some(Doing::Rests));
                };
                let most_kg = self.gear.machine.lifts_kg(hand.machine.kind);
                let ahead = hand.world(forks - DVec3::Z * (LOOKS_AHEAD_M * 0.5));
                let near = self.lying_near(physics, ahead, LOOKS_AHEAD_M * 0.5 + 1.0);
                let next = near
                    .into_iter()
                    .filter(|lying| {
                        let off = hand.local(lying.middle) - forks;
                        let foot_m = off.y - f64::from(lying.half_m.y);
                        matches!(lying.load, Load::Loose(_))
                            && lying.mass_kg < most_kg
                            && off.x.abs() < OFF_LINE_M
                            && off.z < 0.2
                            && foot_m.abs() < 0.4
                    })
                    .min_by(|a, b| {
                        let far = |lying: &Lying| -hand.local(lying.middle).z;
                        far(a).total_cmp(&far(b))
                    });
                let next = next.map_or(Doing::Rests, |lying| Doing::Goes(lying.middle));
                (still, Some(next))
            }
            Doing::Rests => (still, None),
            Doing::Goes(middle) => {
                let forks = holds_at(hand.machine.kind, &hand.machine.joints);
                let off = hand.local(middle) - forks.unwrap_or(DVec3::ZERO);
                let (controls, is_there) = drive(along_m - off.z);
                (controls, is_there.then_some(Doing::Lifts(along_m, 0.0)))
            }
            Doing::Lowers(_) => (still, Some(Doing::Rests)),
            Doing::Lifts(from_m, _) => {
                let raise = MachineControls {
                    raise: 0.7,
                    ..still
                };
                if up_m < CARRIES_UP_M {
                    return (raise, None);
                }
                let next = if holds.is_some() {
                    // Nearer to where it began one time, and farther away the next.
                    let to_m = if worker.moved.is_multiple_of(2) {
                        from_m - TAKES_M
                    } else {
                        from_m + TAKES_M
                    };
                    Doing::Takes(to_m, 0.0)
                } else {
                    Doing::Sets(from_m, 0.0)
                };
                (still, Some(next))
            }
            Doing::Takes(to_m, _) => {
                let (controls, is_there) = drive(to_m);
                (controls, is_there.then_some(Doing::Sets(to_m, 0.0)))
            }
            Doing::Shows(..) | Doing::Brings(..) => (still, Some(Doing::Sets(0.0, 0.0))),
            Doing::Sets(..) => {
                let lower = MachineControls {
                    raise: -0.6,
                    ..still
                };
                let is_down = up_m < 0.01 && holds.is_none();
                (lower, is_down.then_some(Doing::Leaves))
            }
            Doing::Leaves => {
                let (controls, is_there) = drive(0.0);
                (controls, is_there.then_some(Doing::Rests))
            }
        }
    }
}
