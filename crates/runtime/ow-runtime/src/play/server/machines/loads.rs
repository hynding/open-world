//! Loads on forks and on lines.

use super::{Held, Hold, TOLD_FOR_S};
use crate::play::server::haul::{End, stretched};
use crate::play::server::kerb::PlaceKey;
use crate::play::server::offered::Sight;
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_destruction::impact_energy_j;
use ow_flight::SlingRules;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId, PrimitiveShape};
use ow_sound::NoiseKind;
use ow_vehicles::{Machine, MachineKind, hangs_from, holds_at};

/// How far the middle of something may be from the middle of the forks to be taken up, along
/// them and aside, in metres.
const ALONG_M: f64 = 0.85;
const ASIDE_M: f64 = 0.45;
/// How far its foot may be under the upper side of the forks, as a pallet's is, and over it, in
/// metres.
const FOOT_UNDER_M: f64 = 0.2;
const FOOT_OVER_M: f64 = 0.12;
/// How much of its own height over it something may lie to be carried along on top, in metres.
const UPON_M: f64 = 2.6;
/// What is this far from where the forks have it has slipped off, in metres.
const SLIPS_AT_M: f64 = 0.7;
/// Something that stays this far over the forks as they go down lies on something else, in
/// metres.
const LIES_AT_M: f64 = 0.07;
/// How soon a load on forks is where they have it: the share of the way a second.
const DRAWN_PER_S: f64 = 10.0;
/// The fastest it is drawn there beside the speed of the forks, in metres per second.
const DRAWN_MOST_M_S: f64 = 2.5;
/// How soon what lies on a load goes as fast as it does, as a share a tick.
const UPON_SHARE: f32 = 0.35;
/// What a line holds, in newtons: more than any machine lifts.
const LINE_BREAKS_N: f64 = 400_000.0;
/// How fast what swings on one is steadied by its driver, as a share a second.
const STEADIES_A_SECOND: f64 = 0.9;
/// The share of its turning that what hangs there keeps from tick to tick.
const TURNS_ON: f32 = 0.95;
/// The shortest and the longest chain round the bucket of a digger, in metres.
const CHAIN_M: (f64, f64) = (0.35, 1.6);
/// How thick a line is drawn, in metres, and its colour.
/// How high something falls that is set down, for the sound of it, in metres per second.
const SET_DOWN_M_S: f64 = 0.5;

/// Something a machine could take up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Load {
    Loose(BodyId),
    Car(BodyId),
    /// A car at the kerb that has yet to be woken.
    Parked(PlaceKey),
    /// A thing of the map that stands by itself.
    Standing(super::StandingKey),
}

/// A load where it lies: the middle of it, half its size and what it weighs.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lying {
    pub(super) load: Load,
    pub(super) middle: DVec3,
    pub(super) half_m: Vec3,
    pub(super) mass_kg: f64,
}

/// A machine that could take something up: which it is, and where.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hand {
    pub(super) id: NetId,
    pub(super) machine: Machine,
    pub(super) at: Transform,
}

impl Hand {
    /// A place of its own axes in the world.
    pub(super) fn world(&self, local: DVec3) -> DVec3 {
        self.at.translation + self.at.rotation.as_dquat() * local
    }

    /// A place in the world in its own axes.
    pub(super) fn local(&self, world: DVec3) -> DVec3 {
        self.at.rotation.as_dquat().inverse() * (world - self.at.translation)
    }

    /// Where its line hangs from in the world, if it has one.
    pub(super) fn hangs_from(&self) -> Option<DVec3> {
        Some(self.world(hangs_from(self.machine.kind, &self.machine.joints)?))
    }

    /// Where its hook is while nothing hangs there.
    fn hook(&self) -> Option<DVec3> {
        let from = self.hangs_from()?;
        let down_m = if self.machine.kind.is_crane() {
            self.machine.joints[2]
        } else {
            0.0
        };
        Some(from - LocalFrame::at(Geodetic::from_ecef(from)).up * down_m)
    }
}

impl PlayServer {
    pub(super) fn hand(&self, index: usize, context: &ServerContext<'_>) -> Option<Hand> {
        let unit = self.crafts.get(index)?;
        Some(Hand {
            id: unit.net_id,
            machine: unit.craft.machine()?.machine,
            at: *context.world.get::<Transform>(unit.entity)?,
        })
    }

    /// The same without the world at hand: where the machine stands, as if on the level.
    fn level_hand(&self, player: &Player) -> Option<Hand> {
        let unit = self.ridden(player)?;
        let machine = unit.craft.machine()?.machine;
        let frame = LocalFrame::at(unit.place);
        let turned = frame.orientation() * ow_math::DQuat::from_rotation_y(-machine.heading_rad);
        Some(Hand {
            id: unit.net_id,
            machine,
            at: Transform::from_translation(frame.origin).with_rotation(turned.as_quat()),
        })
    }

    /// Everything within `within_m` of a place that could be taken up.
    pub(super) fn lying_near(
        &self,
        physics: &dyn PhysicsPort,
        at: DVec3,
        within_m: f64,
    ) -> Vec<Lying> {
        let is_near = |middle: DVec3| middle.distance(at) <= within_m;
        let free = |body: BodyId| !self.machines.holds(body) && self.slings.holds_not(body);
        let loose = self.props.iter().filter(|prop| free(prop.body));
        let loose = loose.filter_map(|prop| {
            let middle = physics.body_state(prop.body).ok()?.transform.translation;
            is_near(middle).then_some(Lying {
                load: Load::Loose(prop.body),
                middle,
                half_m: prop.size_m * 0.5,
                mass_kg: f64::from(prop.mass_kg),
            })
        });
        let size = |made: &ow_vehicles::CarRules| {
            Vec3::new(
                made.width_m as f32,
                made.height_m as f32,
                made.length_m as f32,
            ) * 0.5
        };
        let cars = self.cars.iter().filter(|unit| {
            !unit.gone && unit.driver.is_none() && free(unit.body) && !self.is_hitched_behind(unit)
        });
        let cars = cars.filter_map(|unit| {
            let middle = physics.body_state(unit.body).ok()?.transform.translation;
            is_near(middle).then(|| Lying {
                load: Load::Car(unit.body),
                middle,
                half_m: size(&unit.made),
                mass_kg: unit.made.mass_kg,
            })
        });
        let parked = self.kerb.standing().filter_map(|(key, kind, place, _)| {
            let made = kind.rules(&self.car_rules);
            let half_m = size(&made);
            let up = LocalFrame::at(place).up * f64::from(half_m.y);
            let middle = place.to_ecef() + up;
            is_near(middle).then_some(Lying {
                load: Load::Parked(key),
                middle,
                half_m,
                mass_kg: made.mass_kg,
            })
        });
        let standing = self.damage.outdoors().filter_map(|(key, kind, foot, _)| {
            if !kind.is_lifted() {
                return None;
            }
            let (wide_m, deep_m, high_m) = kind.size_m();
            let half_m = DVec3::new(wide_m, high_m, deep_m).as_vec3() * 0.5;
            let up = LocalFrame::at(Geodetic::from_ecef(foot)).up;
            let middle = foot + up * f64::from(half_m.y);
            is_near(middle).then_some(Lying {
                load: Load::Standing(key),
                middle,
                half_m,
                mass_kg: kind.mass_kg(),
            })
        });
        loose.chain(cars).chain(parked).chain(standing).collect()
    }

    /// What the forks of a machine are under, if anything.
    fn over_forks(&self, physics: &dyn PhysicsPort, hand: &Hand) -> Option<Lying> {
        let forks = holds_at(hand.machine.kind, &hand.machine.joints)?;
        let near = self.lying_near(physics, hand.world(forks), ALONG_M + 3.0);
        near.into_iter()
            .filter_map(|lying| {
                let off = hand.local(lying.middle) - forks;
                let foot_m = off.y - f64::from(lying.half_m.y);
                let is_over = off.x.abs() <= ASIDE_M
                    && off.z.abs() <= ALONG_M
                    && (-FOOT_UNDER_M..=FOOT_OVER_M).contains(&foot_m);
                is_over.then_some((lying, off.x.hypot(off.z)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(lying, _)| lying)
    }

    /// What is nearest to the hook of a machine, within reach: by its upper side.
    pub(super) fn at_hook(&self, physics: &dyn PhysicsPort, hand: &Hand) -> Option<Lying> {
        let hook = hand.hook()?;
        let within_m = self.gear.machine.hooks_within_m.max(0.0);
        let up = LocalFrame::at(Geodetic::from_ecef(hook)).up;
        self.lying_near(physics, hook, within_m + 4.0)
            .into_iter()
            .map(|lying| {
                let top = lying.middle + up * f64::from(lying.half_m.y);
                (lying, top.distance(hook))
            })
            .filter(|(_, far_m)| *far_m <= within_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(lying, _)| lying)
    }

    /// Makes sure that there is a body for something to be taken up: a car at the kerb wakes
    /// and a thing of the map comes loose.
    fn body_for(&mut self, load: Load, context: &mut ServerContext<'_>) -> Option<BodyId> {
        match load {
            Load::Loose(body) | Load::Car(body) => Some(body),
            Load::Parked(key) => {
                let index = self.wake(key, context)?;
                self.cars.get(index).map(|unit| unit.body)
            }
            Load::Standing(key) => self.take_loose(key, context),
        }
    }

    /// What lies on something, and what all of that weighs in kilograms.
    fn upon(&self, physics: &dyn PhysicsPort, lying: &Lying) -> (Vec<BodyId>, f64) {
        let Load::Loose(own) = lying.load else {
            return (Vec::new(), 0.0);
        };
        let Ok(state) = physics.body_state(own) else {
            return (Vec::new(), 0.0);
        };
        let back = state.transform.rotation.inverse();
        let mut upon = Vec::new();
        let mut weighs_kg = 0.0;
        for prop in self.props.iter().filter(|prop| prop.body != own) {
            let Ok(other) = physics.body_state(prop.body) else {
                continue;
            };
            let off = back.rotate((other.transform.translation - lying.middle).as_vec3());
            let is_upon = off.x.abs() < lying.half_m.x + 0.1
                && off.z.abs() < lying.half_m.z + 0.1
                && f64::from(off.y) > 0.0
                && f64::from(off.y) < UPON_M;
            if is_upon && !self.machines.holds(prop.body) {
                upon.push(prop.body);
                weighs_kg += f64::from(prop.mass_kg);
            }
        }
        (upon, weighs_kg)
    }

    /// Has every pair of forks that goes up take along what it is under.
    pub(super) fn take_up_on_forks(&mut self, context: &mut ServerContext<'_>) {
        for index in 0..self.crafts.len() {
            let Some(hand) = self.hand(index, context) else {
                continue;
            };
            let kind = hand.machine.kind;
            if !kind.has_forks()
                || hand.machine.going[0] <= 0.0
                || self.machines.held_by(hand.id).is_some()
            {
                continue;
            }
            let Some(mut lying) = self.over_forks(context.ports.physics.as_ref(), &hand) else {
                continue;
            };
            let (upon, upon_kg) = self.upon(context.ports.physics.as_ref(), &lying);
            if lying.mass_kg + upon_kg > self.gear.machine.lifts_kg(kind) {
                let peer = self.crafts.get(index).and_then(|unit| unit.rider);
                self.say_of_machine(peer, "That is too heavy for it.", context);
                continue;
            }
            let Some(body) = self.body_for(lying.load, context) else {
                continue;
            };
            let Ok(state) = context.ports.physics.body_state(body) else {
                continue;
            };
            lying.middle = state.transform.translation;
            let Some(forks) = holds_at(kind, &hand.machine.joints) else {
                continue;
            };
            self.machines.held.push(Held {
                by: hand.id,
                body,
                mass_kg: lying.mass_kg + upon_kg,
                half_m: lying.half_m,
                hold: Hold::Forks {
                    off_m: hand.local(lying.middle) - forks,
                    turn: upright(hand.at.rotation.inverse() * state.transform.rotation),
                    was: None,
                    upon,
                },
            });
            self.took_up(lying.mass_kg + upon_kg, lying.middle, context);
        }
    }

    fn took_up(&mut self, mass_kg: f64, at: DVec3, context: &mut ServerContext<'_>) {
        self.machines.watch.lifted += 1;
        self.noise.make(NoiseKind::Clank, at, 0.0);
        let line = format!("a machine takes up something of {mass_kg:.0} kg");
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }

    /// Tells whoever works a machine something.
    pub(super) fn say_of_machine(
        &mut self,
        peer: Option<PeerId>,
        words: &str,
        context: &ServerContext<'_>,
    ) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = peer.and_then(|peer| self.players.get_mut(&peer)) {
            player.said = Some((words.to_owned(), until_s));
        }
    }

    /// The grapple control of somebody at a machine: hooks up what is at the hook, or lets go
    /// of what hangs there. Returns false when they are at none.
    pub(in crate::play::server) fn machine_hooks(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(index) = self.players.get(&peer).and_then(|player| player.riding) else {
            return false;
        };
        let Some(hand) = self.hand(index, context) else {
            return false;
        };
        if self.machines.held_by(hand.id).is_some() {
            if !hand.machine.kind.has_forks() {
                self.set_load_down(hand.id, context);
            }
            return true;
        }
        if hand.machine.kind.has_forks() {
            return true;
        }
        let words = self.hook_up_with(peer, &hand, context);
        self.say_of_machine(Some(peer), words, context);
        true
    }

    /// Hooks up what is at the hook of a machine and says what came of it.
    fn hook_up_with(
        &mut self,
        peer: PeerId,
        hand: &Hand,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        let kind = hand.machine.kind;
        let Some(lying) = self.at_hook(context.ports.physics.as_ref(), hand) else {
            return "There is nothing at the hook. Lower it onto something.";
        };
        let (_, upon_kg) = self.upon(context.ports.physics.as_ref(), &lying);
        if lying.mass_kg + upon_kg > self.gear.machine.lifts_kg(kind) {
            return "That is too heavy for it.";
        }
        if matches!(lying.load, Load::Parked(_)) {
            // Whoever lifts someone's car means to take it.
            self.offend_if_seen(peer, ow_agents::Offence::TakeCar, context);
        }
        if self.hang_on_line(hand, &lying, context).is_none() {
            return "";
        }
        "It is hooked up. Space lifts it."
    }

    pub(super) fn hang_on_line(
        &mut self,
        hand: &Hand,
        lying: &Lying,
        context: &mut ServerContext<'_>,
    ) -> Option<()> {
        let from = hand.hangs_from()?;
        let body = self.body_for(lying.load, context)?;
        let end = End::on(body, Vec3::Y * lying.half_m.y, lying.mass_kg);
        let (at, _) = end.state(context.ports.physics.as_ref())?;
        let long_m = from.distance(at);
        let (line, _) = spawn_replicated(
            context.world,
            stretched(from, at),
            Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: Vec3::new(
                    crate::play::MACHINE_LINE_THICK_M,
                    crate::play::MACHINE_LINE_THICK_M,
                    1.0,
                ),
                color: crate::play::MACHINE_LINE_COLOR,
            },
        );
        // The line is as long as it is now: nothing is jerked.
        let unit = self.crafts.iter_mut().find(|unit| unit.net_id == hand.id)?;
        if let Some(worked) = unit.craft.machine_mut()
            && hand.machine.kind.is_crane()
        {
            worked.machine.joints[2] = long_m;
            worked.machine.going[2] = 0.0;
        }
        self.machines.held.push(Held {
            by: hand.id,
            body,
            mass_kg: lying.mass_kg,
            half_m: lying.half_m,
            hold: Hold::Line {
                end,
                line,
                long_m: long_m.clamp(CHAIN_M.0, CHAIN_M.1),
                was: None,
            },
        });
        self.took_up(lying.mass_kg, lying.middle, context);
        if hand.machine.kind.is_crane() {
            // Whoever works it warns those below.
            self.noise.make(NoiseKind::CraneHorn, from, 0.0);
        }
        Some(())
    }

    /// Has a machine let go of what it holds, if it holds anything.
    pub(in crate::play::server) fn set_load_down(
        &mut self,
        machine: NetId,
        context: &mut ServerContext<'_>,
    ) {
        let Some(index) = self
            .machines
            .held
            .iter()
            .position(|held| held.by == machine)
        else {
            return;
        };
        let held = self.machines.held.remove(index);
        if let Hold::Line { line, .. } = held.hold {
            context.world.despawn(line);
        }
        self.machines.watch.set_down += 1;
        if let Ok(state) = context.ports.physics.body_state(held.body) {
            let at = state.transform.translation;
            self.machines.watch.lies_at = Some(Geodetic::from_ecef(at));
            let energy_j = impact_energy_j(held.mass_kg, SET_DOWN_M_S);
            self.noise
                .make(NoiseKind::Clank, state.transform.translation, energy_j);
        }
        let line = "a machine sets its load down";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// Carries along whatever machines hold.
    pub(super) fn step_loads(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut held = std::mem::take(&mut self.machines.held);
        let mut released = Vec::new();
        for one in &mut held {
            let index = self.crafts.iter().position(|unit| unit.net_id == one.by);
            let hand = index.and_then(|index| self.hand(index, context));
            let stays = hand.is_some_and(|hand| match one.hold {
                Hold::Forks { .. } => {
                    self.carry_on_forks(one, &hand, dt, context.ports.physics.as_mut())
                }
                Hold::Line { .. } => self.haul_up(one, &hand, dt, context),
            });
            if !stays {
                released.push(one.by);
            }
        }
        self.machines.held = held;
        for machine in released {
            self.set_load_down(machine, context);
        }
    }

    /// Carries a load on forks for a tick. Returns false once it lies somewhere else.
    fn carry_on_forks(
        &mut self,
        held: &mut Held,
        hand: &Hand,
        dt: f64,
        physics: &mut dyn PhysicsPort,
    ) -> bool {
        let Hold::Forks {
            off_m,
            turn,
            was,
            upon,
        } = &mut held.hold
        else {
            return false;
        };
        let (Some(forks), Ok(state)) = (
            holds_at(hand.machine.kind, &hand.machine.joints),
            physics.body_state(held.body),
        ) else {
            return false;
        };
        let wanted = hand.world(forks + *off_m);
        let off = wanted - state.transform.translation;
        let up = LocalFrame::at(Geodetic::from_ecef(wanted)).up;
        if off.length() > SLIPS_AT_M {
            self.machines.watch.slipped += 1;
            return false;
        }
        let goes_down = hand.machine.going[0] < 0.0;
        let lies = goes_down && -off.dot(up) > LIES_AT_M;
        // Forks that have only just begun to go up are as low as those that have come down.
        let is_down = hand.machine.joints[0] <= 1e-3 && hand.machine.going[0] <= 0.0;
        if lies || is_down {
            let _ = physics.set_body_velocity(held.body, Vec3::ZERO, Vec3::ZERO);
            return false;
        }
        let goes = was.map_or(DVec3::ZERO, |was| (wanted - was) / dt);
        *was = Some(wanted);
        let drawn = off * DRAWN_PER_S;
        let drawn = drawn * (DRAWN_MOST_M_S / drawn.length().max(DRAWN_MOST_M_S));
        let velocity = (goes + drawn).as_vec3();
        let turns =
            turning(state.transform.rotation, hand.at.rotation * *turn) * DRAWN_PER_S as f32;
        let _ = physics.set_body_velocity(held.body, velocity, turns);
        // What lies on it is held by its weight; that it does not slide off at every start is
        // for the sake of whoever drives.
        for body in upon.iter() {
            let Ok(other) = physics.body_state(*body) else {
                continue;
            };
            let level = |v: Vec3| v - up.as_vec3() * v.dot(up.as_vec3());
            let blended =
                other.linear_velocity + level(velocity - other.linear_velocity) * UPON_SHARE;
            let far = other.transform.translation.distance(wanted);
            if far < UPON_M + f64::from(held.half_m.length()) {
                let spin = other.angular_velocity * (1.0 - UPON_SHARE) + turns * UPON_SHARE;
                let _ = physics.set_body_velocity(*body, blended, spin);
            }
        }
        true
    }

    /// Pulls on a load on a line for a tick. Returns false once it is gone.
    fn haul_up(
        &self,
        held: &mut Held,
        hand: &Hand,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Hold::Line {
            end,
            line,
            long_m,
            was,
        } = &mut held.hold
        else {
            return false;
        };
        let physics = context.ports.physics.as_mut();
        let (Some(from), Some((at, goes))) = (hand.hangs_from(), end.state(physics)) else {
            return false;
        };
        let from_goes = was.map_or(DVec3::ZERO, |was| (from - was) / dt);
        *was = Some(from);
        let rules = SlingRules {
            line_m: if hand.machine.kind.is_crane() {
                hand.machine.joints[2].abs()
            } else {
                *long_m
            },
            breaks_n: LINE_BREAKS_N,
            steadies_a_second: STEADIES_A_SECOND,
            ..SlingRules::default()
        };
        let way = from - at;
        let along = way.normalize_or(DVec3::Y);
        let parts = from_goes - goes;
        let pull_n = rules
            .pull_n(way.length(), parts.dot(along), end.mass_kg)
            .min(rules.breaks_n);
        if pull_n > 0.0 {
            let aside = parts - along * parts.dot(along);
            let steadies = aside * (end.mass_kg * rules.steadies_a_second);
            end.pull((along * pull_n).as_vec3(), at, physics);
            end.pull(steadies.as_vec3(), at, physics);
            if let Ok(state) = physics.body_state(held.body) {
                let _ = physics.set_body_velocity(
                    held.body,
                    state.linear_velocity,
                    state.angular_velocity * TURNS_ON,
                );
            }
        }
        if let Some(transform) = context.world.get_mut::<Transform>(*line) {
            *transform = stretched(from, at);
        }
        true
    }

    /// What whoever works a machine can do with it just now.
    pub(in crate::play::server) fn machine_prompt(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
    ) -> Option<&'static str> {
        let hand = self.level_hand(player)?;
        let unit = self.ridden(player)?;
        let worked = unit.craft.machine()?;
        let kind = hand.machine.kind;
        let holds = self.machines.held_by(hand.id).is_some();
        Some(match (kind, holds) {
            (MachineKind::Forklift | MachineKind::PalletTruck, true) => {
                "C sets it down, Space lifts it higher"
            }
            (MachineKind::Forklift | MachineKind::PalletTruck, false) => {
                if self.over_forks(physics, &hand).is_some() {
                    "Space lifts what is on the forks"
                } else if kind == MachineKind::Forklift {
                    "Drive the forks under a pallet. Press E to get out"
                } else {
                    "Drive the forks under a pallet. Press E to step off"
                }
            }
            (_, true) => "Press G to let go of what hangs on the hook",
            (MachineKind::Digger, false) => {
                if worked.bucket_l > 0.0 {
                    "Press F to empty the bucket"
                } else if self.at_hook(physics, &hand).is_some() {
                    "Press F to dig, G to hang what is there on the bucket"
                } else {
                    "Press F to dig, E to get out"
                }
            }
            (MachineKind::QuayCrane | MachineKind::TowerCrane, false) => {
                if self.at_hook(physics, &hand).is_some() {
                    "Press G to hook up what is below"
                } else {
                    "Bring the hook down to something. Press E to step away"
                }
            }
        })
    }

    /// What those words are about.
    pub(in crate::play::server) fn machine_load_sight(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
    ) -> Option<Sight> {
        let hand = self.level_hand(player)?;
        if self.machines.held_by(hand.id).is_some() {
            return None;
        }
        let lying = if hand.machine.kind.has_forks() {
            self.over_forks(physics, &hand)?
        } else {
            self.at_hook(physics, &hand)?
        };
        match lying.load {
            Load::Loose(body) => {
                let prop = self.props.iter().find(|prop| prop.body == body)?;
                Some(Sight::Entity(prop.entity))
            }
            Load::Car(body) => {
                let unit = self.cars.iter().find(|unit| unit.body == body)?;
                Some(Sight::Net(unit.net_id))
            }
            Load::Parked(_) => None,
            Load::Standing(key) => {
                let mut outdoors = self.damage.outdoors();
                let (_, kind, foot, heading_rad) = outdoors.find(|(at, ..)| *at == key)?;
                let (wide_m, deep_m, high_m) = kind.size_m();
                let size_m = (wide_m, high_m, deep_m);
                Some(Sight::spot(Geodetic::from_ecef(foot), heading_rad, size_m))
            }
        }
    }
}

/// The part of a turn that is about the upright, so that what was taken up askew is level.
fn upright(turn: Quat) -> Quat {
    let ahead = turn.rotate(-Vec3::Z);
    Quat::from_rotation_y((-ahead.x).atan2(-ahead.z))
}

/// How far something has to turn from one way to another: about which axis, in radians.
fn turning(from: Quat, to: Quat) -> Vec3 {
    let by = to * from.inverse();
    let by = if by.w < 0.0 {
        Quat::from_xyzw(-by.x, -by.y, -by.z, -by.w)
    } else {
        by
    };
    // Twice the axis times the sine of half the angle, which is the angle while it is small.
    Vec3::new(by.x, by.y, by.z) * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lies_askew_is_taken_up_level() {
        let yaw = Quat::from_rotation_y(0.7);
        let askew = yaw * Quat::from_rotation_x(0.2);
        assert!(upright(askew).angle_between(yaw) < 1e-3);
    }

    #[test]
    fn a_load_turns_the_short_way_round() {
        let (from, to) = (Quat::from_rotation_y(0.1), Quat::from_rotation_y(0.3));
        let turns = turning(from, to);
        assert!((turns.y - 0.2).abs() < 1e-3 && turns.x.abs() < 1e-6);
        let back = Quat::from_xyzw(-to.x, -to.y, -to.z, -to.w);
        assert!((turning(from, back).y - 0.2).abs() < 1e-3);
    }
}
