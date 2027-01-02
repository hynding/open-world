//! Machines that lift, carry, dig and set down: a forklift, a pallet truck, a small digger and
//! two cranes.
//!
//! A machine is a place to stand, a way to roll for those that do, and a few joints that its
//! driver moves. Where its parts are follows from the joints alone ([`links`]), so that
//! whoever draws one and whoever works out what it holds agree without a word between them.
//!
//! A machine's own axes are X to the right, Y up and -Z ahead, with the origin on the ground
//! under its middle.

mod links;

pub use links::{Link, MOST_LINKS, hangs_from, holds_at, links};

use ow_rules::rule_struct;
use std::f64::consts::TAU;

/// How many numbers say how a machine's joints stand.
pub const JOINTS: usize = 4;
/// How finely the joints are told to others: steps to a metre, to a radian or to the whole of
/// what goes from 0 to 1.
const STEPS_PER_UNIT: f64 = 512.0;
/// How soon a joint reaches the speed it is asked for, in seconds.
const EASES_S: f64 = 0.35;
/// The same for the arm of a tower crane, which has tonnes at its far end.
const TOWER_EASES_S: f64 = 1.6;
/// Within this of where it is to look, an arm slows down, in radians.
const SLOWS_WITHIN_RAD: f64 = 0.25;

/// What a machine is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MachineKind {
    /// A forklift with a seat.
    Forklift,
    /// An electric pallet truck whose driver stands behind it.
    PalletTruck,
    /// A small digger on tracks.
    Digger,
    /// A crane with a short arm that stands on a quay.
    QuayCrane,
    /// The arm of a tower crane, on top of a mast that stands by itself.
    TowerCrane,
}

impl MachineKind {
    /// Every kind, in the order of their numbers on the wire.
    pub const ALL: [Self; 5] = [
        Self::Forklift,
        Self::PalletTruck,
        Self::Digger,
        Self::QuayCrane,
        Self::TowerCrane,
    ];

    /// Its number on the wire.
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The kind with a number, if there is one.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// Whether it goes from place to place; a crane stays where it stands.
    pub fn rolls(self) -> bool {
        !self.is_crane()
    }

    /// Whether what it lifts hangs on a line from an arm.
    pub fn is_crane(self) -> bool {
        matches!(self, Self::QuayCrane | Self::TowerCrane)
    }

    /// Whether it lifts on forks.
    pub fn has_forks(self) -> bool {
        matches!(self, Self::Forklift | Self::PalletTruck)
    }

    /// How wide, high and long the part is that stands on the ground and is walked round, in
    /// metres. The forks reach out of it.
    pub fn body_m(self) -> [f64; 3] {
        match self {
            Self::Forklift => [1.12, 2.1, 2.1],
            Self::PalletTruck => [0.78, 1.35, 1.15],
            Self::Digger => [1.4, 2.16, 1.9],
            Self::QuayCrane => [1.3, 2.9, 1.3],
            Self::TowerCrane => [1.7, 2.0, 1.7],
        }
    }

    /// How its joints stand while nobody works it. The arm of a tower crane is `jib_m` metres
    /// over the foot of its mast, which is nothing to the others.
    pub fn at_rest(self, jib_m: f64) -> [f64; JOINTS] {
        match self {
            Self::Forklift | Self::PalletTruck => [0.0; JOINTS],
            Self::Digger => [0.0, 1.65, 1.0, 0.35],
            Self::QuayCrane => [0.0, 2.6, 2.1, 0.0],
            Self::TowerCrane => [0.0, 12.0, 4.0, jib_m],
        }
    }
}

rule_struct! {
    /// What working machines can do.
    pub struct MachineRules under "machine" {
        /// 1 lets machines be worked; 0 leaves them standing.
        enabled: 1.0,
        /// The heaviest thing a forklift lifts, in kilograms.
        forklift_lifts_kg: 1_800.0,
        /// The same for a pallet truck.
        pallet_truck_lifts_kg: 1_600.0,
        /// The same for a small digger with a chain round its bucket.
        digger_lifts_kg: 600.0,
        /// The same for a crane on a quay.
        quay_crane_lifts_kg: 2_500.0,
        /// The same for a tower crane.
        tower_crane_lifts_kg: 5_000.0,
        /// How fast a forklift goes, in metres per second.
        forklift_m_s: 4.5,
        /// The same for a pallet truck.
        pallet_truck_m_s: 2.4,
        /// The same for a small digger.
        digger_m_s: 1.3,
        /// How high a forklift lifts, in metres.
        forklift_lifts_m: 3.0,
        /// How fast forks go up and down, in metres per second.
        forks_m_s: 0.45,
        /// How fast a hook goes up and down, in metres per second.
        hoist_m_s: 1.6,
        /// How fast a trolley goes along the arm of a tower crane, in metres per second.
        trolley_m_s: 2.2,
        /// How fast a tower crane turns, in radians per second.
        tower_turns_rad_s: 0.16,
        /// How fast a crane on a quay and a digger turn, in radians per second.
        turns_rad_s: 0.7,
        /// How much earth a digger takes at once, in litres.
        bucket_l: 60.0,
        /// How much earth comes out of one hole at most, in litres.
        hole_most_l: 1_500.0,
        /// How full the bucket gets in clay, which sticks together, from 0 to 1.
        clay_share: 0.65,
        /// The same in earth full of stones.
        stony_share: 0.75,
        /// The same in soft rock, which it breaks up. Hard rock stops it.
        soft_rock_share: 0.3,
        /// How long it takes a digger to fill its bucket or to empty it, in seconds.
        digs_s: 1.4,
        /// How far from the hook something may be to be hooked up, in metres.
        hooks_within_m: 2.2,
        /// 1 has townspeople work cranes over building sites and forklifts in yards on every
        /// day but Sunday; 0 leaves them to players.
        workers: 1.0,
        /// From what hour of the day they do, and until what hour.
        works_from_hour: 8.0,
        /// See `works_from_hour`.
        works_until_hour: 17.0,
    }
}

impl MachineRules {
    /// The heaviest thing such a machine lifts, in kilograms.
    pub fn lifts_kg(&self, kind: MachineKind) -> f64 {
        match kind {
            MachineKind::Forklift => self.forklift_lifts_kg,
            MachineKind::PalletTruck => self.pallet_truck_lifts_kg,
            MachineKind::Digger => self.digger_lifts_kg,
            MachineKind::QuayCrane => self.quay_crane_lifts_kg,
            MachineKind::TowerCrane => self.tower_crane_lifts_kg,
        }
        .max(0.0)
    }

    /// How fast it goes ahead, in metres per second.
    pub fn speed_m_s(&self, kind: MachineKind) -> f64 {
        match kind {
            MachineKind::Forklift => self.forklift_m_s,
            MachineKind::PalletTruck => self.pallet_truck_m_s,
            MachineKind::Digger => self.digger_m_s,
            MachineKind::QuayCrane | MachineKind::TowerCrane => 0.0,
        }
        .max(0.0)
    }

    /// Each joint's least and most, and how fast it goes, in its own units and those a second.
    /// A turn has no ends.
    fn joint(&self, kind: MachineKind, joint: usize, jib_m: f64) -> Span {
        let to = |least: f64, most: f64, fast: f64| Span { least, most, fast };
        match (kind, joint) {
            (MachineKind::Forklift, 0) => {
                to(0.0, self.forklift_lifts_m.clamp(0.1, 3.4), self.forks_m_s)
            }
            (MachineKind::PalletTruck, 0) => to(0.0, PALLET_TRUCK_LIFTS_M, self.forks_m_s * 0.3),
            (MachineKind::Digger, 0) | (MachineKind::QuayCrane, 0) => {
                to(f64::NEG_INFINITY, f64::INFINITY, self.turns_rad_s)
            }
            (MachineKind::Digger, 1) => to(0.95, 2.6, 0.9),
            (MachineKind::Digger, 2) => to(-0.25, 2.5, 0.8),
            (MachineKind::Digger, 3) => to(0.0, 1.0, 1.0 / self.digs_s.max(0.1)),
            (MachineKind::QuayCrane, 1) => to(1.5, 5.0, 0.7),
            (MachineKind::QuayCrane, 2) => to(0.6, 12.0, self.hoist_m_s * 0.6),
            (MachineKind::TowerCrane, 0) => {
                to(f64::NEG_INFINITY, f64::INFINITY, self.tower_turns_rad_s)
            }
            (MachineKind::TowerCrane, 1) => to(3.0, 28.0, self.trolley_m_s),
            // Down to a little under its own foot: the ground may fall away.
            (MachineKind::TowerCrane, 2) => to(1.5, (jib_m + 4.0).max(2.0), self.hoist_m_s),
            (MachineKind::TowerCrane, 3) => to(jib_m, jib_m, 0.0),
            _ => to(0.0, 0.0, 0.0),
        }
    }
}

/// How high a pallet truck lifts, in metres: just off the floor.
const PALLET_TRUCK_LIFTS_M: f64 = 0.12;

/// Between what a joint goes, and how fast.
#[derive(Debug, Clone, Copy)]
struct Span {
    least: f64,
    most: f64,
    fast: f64,
}

/// What the driver of a machine asks of it. All but the directions go from -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MachineControls {
    /// Ahead and back for one that rolls; out and in for the arm of a crane.
    pub forward: f64,
    /// To the right: steering for one that rolls, turning for a crane.
    pub right: f64,
    /// Up and down: the forks, the arm of a digger or the hook of a crane.
    pub raise: f64,
    /// The compass direction the arm of a digger is to turn to, in radians, if any.
    pub arm_to_rad: Option<f64>,
    /// How far out the arm of a digger is to reach, from 0 for near to 1 for far, if it is to
    /// move.
    pub arm_out: Option<f64>,
    /// Whether the bucket of a digger is to be curled up, if it is to move.
    pub curls: Option<bool>,
}

/// A machine and how it stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Machine {
    /// What it is.
    pub kind: MachineKind,
    /// The compass direction it points, in radians.
    pub heading_rad: f64,
    /// How fast it goes ahead, in metres per second. Negative going back.
    pub speed_m_s: f64,
    /// How its joints stand: for forks how high they are, in metres; for a digger how far its
    /// arm is turned to the right, in radians, how far out its bucket hangs and how high, in
    /// metres, and how far that is curled, 0 to 1; for a crane how far it is turned, in
    /// radians, how far out its hook is and how long its line, in metres, and for a tower crane
    /// how high its arm is over the foot of its mast, in metres.
    pub joints: [f64; JOINTS],
    /// How fast each of them goes, in the same units a second.
    pub going: [f64; JOINTS],
}

impl Machine {
    /// One at rest. The arm of a tower crane is `jib_m` metres over the foot of its mast.
    pub fn at_rest(kind: MachineKind, heading_rad: f64, jib_m: f64) -> Self {
        Self {
            kind,
            heading_rad,
            speed_m_s: 0.0,
            joints: kind.at_rest(jib_m),
            going: [0.0; JOINTS],
        }
    }

    /// Goes on for `dt_seconds`: turns, gathers speed and moves its joints. Where it gets to is
    /// for whoever knows the ground and the walls. `held` is how heavy what it holds is, as a
    /// share of the most it lifts: a load makes it slower.
    pub fn step(
        &mut self,
        controls: &MachineControls,
        rules: &MachineRules,
        held: f64,
        dt_seconds: f64,
    ) {
        if !(dt_seconds > 0.0 && dt_seconds.is_finite()) {
            return;
        }
        let unit = |value: f64| {
            if value.is_finite() {
                value.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let slow = 1.0 - SLOWED_BY_LOAD * unit(held).max(0.0);
        let (forward, right, raise) = (
            unit(controls.forward),
            unit(controls.right),
            unit(controls.raise),
        );
        if self.kind.rolls() {
            self.roll(
                forward,
                right,
                rules.speed_m_s(self.kind) * slow,
                dt_seconds,
            );
        }
        let asked: [Ask; JOINTS] = match self.kind {
            MachineKind::Forklift | MachineKind::PalletTruck => {
                [Ask::Go(raise), Ask::Stay, Ask::Stay, Ask::Stay]
            }
            MachineKind::Digger => {
                let turned = controls.arm_to_rad.filter(|to| to.is_finite());
                let reach = controls.arm_out.filter(|out| out.is_finite());
                let span = rules.joint(self.kind, 1, 0.0);
                [
                    turned.map_or(Ask::Stay, |to| Ask::Turn(to - self.heading_rad)),
                    reach.map_or(Ask::Stay, |out| {
                        Ask::To(span.least + (span.most - span.least) * out.clamp(0.0, 1.0))
                    }),
                    Ask::Go(raise),
                    controls
                        .curls
                        .map_or(Ask::Stay, |up| Ask::To(if up { 1.0 } else { 0.0 })),
                ]
            }
            MachineKind::QuayCrane | MachineKind::TowerCrane => [
                Ask::Go(right),
                Ask::Go(forward),
                // A longer line is a lower hook.
                Ask::Go(-raise),
                Ask::Stay,
            ],
        };
        let jib_m = self.joints[3];
        let eases_s = if self.kind == MachineKind::TowerCrane {
            TOWER_EASES_S
        } else {
            EASES_S
        };
        for (joint, ask) in asked.into_iter().enumerate() {
            let span = rules.joint(self.kind, joint, jib_m);
            let fast = span.fast.max(0.0) * slow;
            let at = self.joints[joint];
            // It slows down in time to stop where it is to.
            let toward = |off: f64, within: f64| fast * (off / within.max(1e-6)).clamp(-1.0, 1.0);
            let wanted = match ask {
                Ask::Stay => 0.0,
                Ask::Go(share) => fast * share,
                Ask::To(to) => toward(to - at, fast * eases_s),
                Ask::Turn(to) => toward(wrapped(to - at), SLOWS_WITHIN_RAD),
            };
            let eased = 1.0 - (-dt_seconds / (eases_s * 0.4)).exp();
            let mut going = self.going[joint] + (wanted - self.going[joint]) * eased;
            let mut next = at + going * dt_seconds;
            if next <= span.least || next >= span.most {
                next = next.clamp(span.least, span.most);
                going = 0.0;
            }
            if span.least == f64::NEG_INFINITY {
                next = wrapped(next);
            }
            self.joints[joint] = next;
            self.going[joint] = going;
        }
    }

    /// Steers and gathers speed.
    fn roll(&mut self, forward: f64, right: f64, fastest_m_s: f64, dt: f64) {
        // Backwards it goes as it does ahead: its driver looks that way.
        let wanted = forward * fastest_m_s;
        let harder = if wanted.abs() < self.speed_m_s.abs() || wanted * self.speed_m_s < 0.0 {
            BRAKES_M_S2
        } else {
            GATHERS_M_S2
        };
        self.speed_m_s += (wanted - self.speed_m_s).clamp(-harder * dt, harder * dt);
        let turns = match self.kind {
            // One track ahead and one back.
            MachineKind::Digger => right * TRACKS_TURN_RAD_S,
            _ => {
                let tight = match self.kind {
                    MachineKind::PalletTruck => 1.0 / 0.75,
                    _ => 1.0 / 1.5,
                };
                // Slower round a corner, or it would fall over; and a little even when it
                // stands, for it turns about its own forks.
                let gripped = (self.speed_m_s * tight).clamp(-STEERS_RAD_S, STEERS_RAD_S);
                let still = if self.speed_m_s < -0.05 { -1.0 } else { 1.0 };
                right
                    * (gripped + still * TURNS_STILL_RAD_S * (1.0 - self.speed_m_s.abs()).max(0.0))
            }
        };
        self.heading_rad = (self.heading_rad + turns * dt).rem_euclid(TAU);
    }

    /// It has run into something and stands.
    pub fn stop(&mut self) {
        self.speed_m_s = 0.0;
    }

    /// How its joints stand as it is told to others. `holds` is whether something hangs on its
    /// line, which then is not drawn hanging straight down.
    pub fn told(&self, holds: bool) -> ToldJoints {
        let mut told = self.joints.map(|joint| {
            (joint * STEPS_PER_UNIT)
                .round()
                .clamp(f64::from(i16::MIN + 1), f64::from(i16::MAX)) as i16
        });
        if holds && self.kind.is_crane() {
            told[2] = -told[2].abs();
        }
        ToldJoints(told)
    }

    /// Everything about it is a number that means something.
    pub fn is_finite(&self) -> bool {
        self.heading_rad.is_finite()
            && self.speed_m_s.is_finite()
            && self
                .joints
                .iter()
                .chain(&self.going)
                .all(|one| one.is_finite())
    }
}

/// How much slower a machine is with the heaviest load it lifts.
const SLOWED_BY_LOAD: f64 = 0.35;
/// How soon one gathers speed and how hard it brakes, in metres per second squared.
const GATHERS_M_S2: f64 = 1.8;
const BRAKES_M_S2: f64 = 4.0;
/// How fast a digger turns on its tracks, in radians per second.
const TRACKS_TURN_RAD_S: f64 = 0.7;
/// The fastest that one on wheels turns, and how fast while it stands, in radians per second.
const STEERS_RAD_S: f64 = 1.1;
const TURNS_STILL_RAD_S: f64 = 0.45;

/// What is asked of a joint.
#[derive(Debug, Clone, Copy)]
enum Ask {
    Stay,
    /// To go at a share of its speed.
    Go(f64),
    /// To go to a place.
    To(f64),
    /// To turn to an angle the short way round.
    Turn(f64),
}

/// An angle as one from -half a turn to half a turn.
fn wrapped(angle_rad: f64) -> f64 {
    (angle_rad + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5
}

/// How the joints of a machine stand, as it is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ToldJoints(pub [i16; JOINTS]);

impl ToldJoints {
    /// The joints in their own units; see [`Machine::joints`]. The line of a crane is less
    /// than nothing long while something hangs on it.
    pub fn joints(self) -> [f64; JOINTS] {
        self.0.map(|told| f64::from(told) / STEPS_PER_UNIT)
    }
}

#[cfg(test)]
mod tests;
