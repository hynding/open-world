//! How working machines move: a forklift, a pallet truck and a small digger over the ground,
//! and the arms of those and of cranes. What they lift is in [`crate::play::server::machines`].

use super::step::{Placed, Tick};
use super::walls::Hull;
use super::{attitude, surface};
use crate::play::server::Around;
use crate::play::server::machines::{Lifted, Work};
use ow_character::heading_vector;
use ow_geo::LocalFrame;
use ow_math::{DQuat, DVec3};
use ow_port_physics::Shape;
use ow_session::{Appearance, PlayerInput};
use ow_vehicles::{Machine, MachineControls, MachineKind, hangs_from};

/// Water deeper than this stops a machine, in metres, and so does ground that rises or falls
/// more than this for each metre ahead.
const WADES_M: f64 = 0.4;
const STEEPEST: f64 = 0.42;
/// How far ahead and aside the ground is felt that a machine stands on, in metres.
const FEELS_AHEAD_M: f64 = 0.8;
const FEELS_ASIDE_M: f64 = 0.5;
/// How fast a machine goes up a kerb or settles behind one, in metres per second for each metre
/// it has to go.
const SETTLES_PER_S: f64 = 9.0;
/// How high over the ground what runs into walls begins, and what runs into low things, in
/// metres.
const WALLS_FROM_M: f64 = 0.4;
const LOW_FROM_M: f64 = 0.09;
/// How much of a load is swept for it, so that what it lies on is not in its way.
const SWEPT_SHARE: f32 = 0.92;
/// Pitching the view between these, in radians, reaches the arm of a digger in and out.
const LOOKS_NEAR_RAD: f64 = -0.95;
const LOOKS_FAR_RAD: f64 = -0.15;
/// How far what hangs on a crane may be from below the end of its arm before the arm waits for
/// it, in metres, and how much more for each metre of line.
const LEANS_M: f64 = 0.5;
const LEANS_SHARE: f64 = 0.1;

/// A machine in the world, and what its driver has set besides its joints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Worked {
    pub(in crate::play::server) machine: Machine,
    /// Whether the bucket of a digger is to be curled up.
    pub(in crate::play::server) curls: bool,
    /// How much earth is in it, in litres.
    pub(in crate::play::server) bucket_l: f64,
    /// The colour of that earth, as linear red, green, blue and alpha.
    pub(in crate::play::server) bucket_color: [f32; 4],
}

impl Worked {
    /// One that stands at rest; see [`Machine::at_rest`].
    pub(in crate::play::server) fn at_rest(
        kind: MachineKind,
        heading_rad: f64,
        jib_m: f64,
    ) -> Self {
        Self {
            machine: Machine::at_rest(kind, heading_rad, jib_m),
            curls: false,
            bucket_l: 0.0,
            bucket_color: [0.0; 4],
        }
    }

    /// How fast it goes over the ground, in metres per second in the axes of its place.
    pub(in crate::play::server) fn velocity(&self) -> DVec3 {
        heading_vector(self.machine.heading_rad) * self.machine.speed_m_s
    }

    /// What its driver asks of it with these controls.
    fn asked(&self, input: &PlayerInput) -> MachineControls {
        let held = |is: bool| f64::from(u8::from(is));
        let pitch_rad = f64::from(input.pitch_rad);
        let out = (pitch_rad - LOOKS_NEAR_RAD) / (LOOKS_FAR_RAD - LOOKS_NEAR_RAD);
        let digs = self.machine.kind == MachineKind::Digger;
        MachineControls {
            forward: f64::from(input.forward),
            right: f64::from(input.right),
            raise: held(input.jump) - held(input.crouch),
            arm_to_rad: digs.then_some(f64::from(input.heading_rad)),
            arm_out: digs.then_some(out.clamp(0.0, 1.0)),
            curls: digs.then_some(self.curls),
        }
    }
}

/// Moves a machine by one tick. Nothing where the world under it has not arrived.
pub(super) fn step(
    worked: &mut Worked,
    tick: &Tick<'_>,
    work: &Work,
    look: Option<&mut Appearance>,
) -> Option<Placed> {
    let &Tick {
        dt,
        around,
        gear,
        height_m,
        ..
    } = tick;
    let controls = match (&tick.input, work.asked) {
        (Some(input), _) => worked.asked(input),
        (None, Some(asked)) => asked,
        (None, None) => MachineControls {
            curls: (worked.machine.kind == MachineKind::Digger).then_some(worked.curls),
            ..MachineControls::default()
        },
    };
    let machine = &mut worked.machine;
    let before_rad = machine.heading_rad;
    let before = *machine;
    machine.step(&controls, &gear.machine, work.held_share, dt);
    if let Some(lifted) = work.lifted.as_ref().filter(|lifted| !lifted.is_on_forks) {
        stands_for_load(machine, &before, lifted, (&around.frame, height_m));
    }
    let mut placed = (
        DVec3::Y * height_m,
        attitude(&around.frame, machine.heading_rad, 0.0, 0.0),
    );
    if machine.kind.rolls() {
        placed = roll(machine, before_rad, tick, work.lifted.as_ref())?;
    }
    if let Some(Appearance::Machine { joints, .. }) = look {
        let told = machine.told(work.lifted.is_some());
        if *joints != told {
            *joints = told;
        }
    }
    Some(placed)
}

/// Has the arm of a crane stand while what hangs on it is held back by a wall: it goes no
/// farther from over its load, and only its winch turns.
fn stands_for_load(
    machine: &mut Machine,
    before: &Machine,
    lifted: &Lifted,
    (frame, height_m): (&LocalFrame, f64),
) {
    if !machine.kind.is_crane() {
        return;
    }
    let load = frame.to_local(lifted.at.translation);
    let off_m = |machine: &Machine| {
        let from = hangs_from(machine.kind, &machine.joints)?;
        let turned = DQuat::from_rotation_y(-machine.heading_rad).rotate(from);
        let off = turned + DVec3::Y * height_m - load;
        Some(off.x.hypot(off.z) - LEANS_M - off.y.max(0.0) * LEANS_SHARE)
    };
    let (Some(was_m), Some(is_m)) = (off_m(before), off_m(machine)) else {
        return;
    };
    if is_m > 0.0 && is_m > was_m {
        let winch = (machine.joints[2], machine.going[2]);
        *machine = *before;
        machine.stop();
        (machine.going[0], machine.going[1]) = (0.0, 0.0);
        (machine.joints[2], machine.going[2]) = winch;
    }
}

/// Rolls one over the ground, as far as what is in its way lets it.
fn roll(
    machine: &mut Machine,
    before_rad: f64,
    tick: &Tick<'_>,
    lifted: Option<&Lifted>,
) -> Option<Placed> {
    let (dt, around, height_m) = (tick.dt, tick.around, tick.height_m);
    let (here, _) = surface(around, 0.0, 0.0, height_m + 1.0)?;
    let feet = DVec3::Y * here;
    let [wide_m, high_m, long_m] = machine.kind.body_m();
    let high = Hull {
        length_m: long_m,
        width_m: wide_m,
        height_m: high_m - WALLS_FROM_M,
    };
    let low = Hull {
        height_m: WALLS_FROM_M - LOW_FROM_M,
        ..high
    };
    let carries = lifted.map(|lifted| lifted.body);
    let high_up = DVec3::Y * (high_m + WALLS_FROM_M) * 0.5;
    let low_up = DVec3::Y * (WALLS_FROM_M + LOW_FROM_M) * 0.5;
    if machine.heading_rad != before_rad
        && high.cannot_turn(
            around,
            feet + high_up,
            (before_rad, machine.heading_rad),
            carries,
        )
    {
        machine.heading_rad = before_rad;
    }
    let ahead = heading_vector(machine.heading_rad);
    let aside = DVec3::new(-ahead.z, 0.0, ahead.x);
    let mut motion = ahead * (machine.speed_m_s * dt);
    for (hull, up) in [(high, high_up), (low, low_up)] {
        let met = hull.against_walls(around, feet + up, machine.heading_rad, motion, carries);
        if let Some(met) = met {
            // It does not slide along a wall: it stands.
            motion = ahead
                * met
                    .moved
                    .dot(ahead)
                    .clamp(-motion.length(), motion.length());
            if motion.dot(ahead) * machine.speed_m_s <= 1e-9 {
                motion = DVec3::ZERO;
            }
            machine.stop();
        }
    }
    if motion != DVec3::ZERO
        && let Some(lifted) = lifted
        && is_in_the_way(around, lifted, motion, machine.speed_m_s > 0.0)
    {
        motion = DVec3::ZERO;
        machine.stop();
    }
    let ground = |out: DVec3, or_m: f64| {
        surface(around, out.x, out.z, here + 1.0).map_or(or_m, |(ground_m, _)| ground_m)
    };
    let (next, water) = surface(around, motion.x, motion.z, here + 1.0).unwrap_or((here, None));
    let way = ahead * (FEELS_AHEAD_M * machine.speed_m_s.signum());
    let rises = (ground(motion + way, next) - next) / FEELS_AHEAD_M;
    let is_deep = water.is_some_and(|level_m| level_m - next > WADES_M);
    let mut up_m = next;
    if motion != DVec3::ZERO && (is_deep || rises.abs() > STEEPEST) {
        machine.stop();
        motion = DVec3::ZERO;
        up_m = here;
    }
    // Smoothly over a kerb, for what lies on the forks not to jump.
    let off_m = up_m - height_m;
    let up_m = height_m + off_m * (SETTLES_PER_S * dt).min(1.0);
    let lean = |way: DVec3, far_m: f64| {
        let (one, other) = (motion + way * far_m, motion - way * far_m);
        let slope = (ground(one, next) - ground(other, next)) / (far_m * 2.0);
        slope.clamp(-STEEPEST, STEEPEST).atan()
    };
    let (pitch_rad, bank_rad) = (lean(ahead, FEELS_AHEAD_M), -lean(aside, FEELS_ASIDE_M));
    Some((
        DVec3::new(motion.x, up_m, motion.z),
        attitude(&around.frame, machine.heading_rad, pitch_rad, bank_rad),
    ))
}

/// Whether what a machine holds before it runs into something on the way.
fn is_in_the_way(around: &Around<'_>, lifted: &Lifted, motion: DVec3, goes_ahead: bool) -> bool {
    if !goes_ahead || !lifted.is_on_forks {
        return false;
    }
    let own = around.ignore;
    let around = Around {
        ignore: Some(lifted.body),
        ..*around
    };
    let shape = Shape::Cuboid {
        half_extents_m: lifted.half_m * SWEPT_SHARE,
    };
    let from = around.frame.to_local(lifted.at.translation);
    let turned: DQuat = lifted.at.rotation.as_dquat();
    around
        .sweep_shape(&shape, from, turned, motion)
        .filter(|(_, body)| own != Some(*body))
        .is_some_and(|(blocked, _)| {
            let normal = blocked.normal.as_dvec3();
            blocked.distance_m < motion.length() && normal.y.abs() < 0.7 && motion.dot(normal) < 0.0
        })
}
