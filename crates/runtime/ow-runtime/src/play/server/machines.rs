//! What working machines take up, carry, set down and dig.
//!
//! Whatever a machine holds stays a body in the physics. Forks carry it along by its speed
//! alone and a line pulls on it, so a load knocks against walls, slips off when it is stopped
//! and the machine is not, and lies where it is set down. How the machines themselves move is
//! in [`super::craft`].

mod cranes;
mod digs;
mod loads;
mod stands;
mod workers;

pub(super) use stands::linear;

use super::PlayServer;
use super::damage::StandingKey;
use super::haul::End;
use crate::ServerContext;
use ow_entity::Entity;
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::NetId;
use ow_vehicles::MachineControls;
use std::collections::BTreeMap;

/// How long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 4.0;

/// What has been done with machines in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MachineWatch {
    /// How many things machines have taken up.
    pub lifted: u32,
    /// How many they have set down or let go of.
    pub set_down: u32,
    /// How many have slipped off a machine.
    pub slipped: u32,
    /// How many buckets of earth have been dug.
    pub dug: u32,
    /// How many of those have been emptied.
    pub emptied: u32,
    /// Where everything is that machines hold now: the middle of each.
    pub loads: Vec<Geodetic>,
    /// Where the last thing was set down: the middle of it.
    pub lies_at: Option<Geodetic>,
    /// Where the machines are, by their numbers, and the compass direction each points in
    /// radians.
    pub machines: Vec<(NetId, Geodetic, f64)>,
}

/// How a machine holds something.
enum Hold {
    /// On its forks.
    Forks {
        /// Where the middle of it is from the forks, in the machine's own axes, in metres.
        off_m: DVec3,
        /// How it is turned in those axes.
        turn: Quat,
        /// Where it was to be a tick ago.
        was: Option<DVec3>,
        /// What lies on it.
        upon: Vec<BodyId>,
    },
    /// On a line.
    Line {
        end: End,
        line: Entity,
        /// How long the line of a digger is, in metres. That of a crane is one of its joints.
        long_m: f64,
        /// Where the line hung from a tick ago.
        was: Option<DVec3>,
    },
}

/// Something a machine holds.
struct Held {
    by: NetId,
    body: BodyId,
    mass_kg: f64,
    half_m: Vec3,
    hold: Hold,
}

/// A thing of the map that a machine has taken from where it stands.
struct Taken {
    key: StandingKey,
    foot: DVec3,
    what: TakenAs,
}

/// What became of it.
enum TakenAs {
    /// A loose thing.
    Loose(BodyId),
    /// A machine that is worked.
    Machine(NetId),
}

/// The machines of a session.
#[derive(Default)]
pub(super) struct Machines {
    held: Vec<Held>,
    taken: Vec<Taken>,
    /// What those are told who have nobody at their controls but somebody of the town.
    asked: BTreeMap<NetId, MachineControls>,
    /// The cranes over building sites near the players, by their tile and their place in it.
    over_sites: BTreeMap<(TileId, usize), NetId>,
    workers: workers::Workers,
    watch: MachineWatch,
}

/// What a machine holds, as it is now.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lifted {
    pub(super) body: BodyId,
    pub(super) half_m: Vec3,
    pub(super) at: Transform,
    pub(super) is_on_forks: bool,
}

/// What one machine has to do with in a tick.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Work {
    /// What it is told by somebody of the town.
    pub(super) asked: Option<MachineControls>,
    /// How heavy what it holds is, as a share of the most it lifts.
    pub(super) held_share: f64,
    pub(super) lifted: Option<Lifted>,
}

impl Machines {
    fn held_by(&self, machine: NetId) -> Option<&Held> {
        self.held.iter().find(|held| held.by == machine)
    }

    fn holds(&self, body: BodyId) -> bool {
        self.held.iter().any(|held| held.body == body)
    }

    /// What a machine that lifts at most `lifts_kg` has to do with now.
    pub(super) fn work(&self, machine: NetId, lifts_kg: f64, physics: &dyn PhysicsPort) -> Work {
        let held = self.held_by(machine);
        Work {
            asked: self.asked.get(&machine).copied(),
            held_share: held.map_or(0.0, |held| held.mass_kg / lifts_kg.max(1.0)),
            lifted: held.and_then(|held| {
                Some(Lifted {
                    body: held.body,
                    half_m: held.half_m,
                    at: physics.body_state(held.body).ok()?.transform,
                    is_on_forks: matches!(held.hold, Hold::Forks { .. }),
                })
            }),
        }
    }
}

impl PlayServer {
    /// One tick of everything that machines do with what is about them.
    pub(super) fn step_machines(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if dt <= 0.0 {
            return;
        }
        self.take_up_on_forks(context);
        self.step_loads(dt, context);
        self.put_taken_back(context);
        self.look_for_cranes(context);
        self.keep_hooks_up(context);
        self.step_workers(dt, context);
        let physics = context.ports.physics.as_ref();
        self.machines.watch.loads = (self.machines.held.iter())
            .filter_map(|held| physics.body_state(held.body).ok())
            .map(|state| Geodetic::from_ecef(state.transform.translation))
            .collect();
        self.machines.watch.machines = (self.crafts.iter())
            .filter(|unit| unit.craft.machine().is_some())
            .map(|unit| (unit.net_id, unit.place, unit.craft.heading_rad()))
            .collect();
        context.world.insert_resource(self.machines.watch.clone());
    }
}
