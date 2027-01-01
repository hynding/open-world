//! Working machines drawn from their parts, each where the joints of the machine have it.

use crate::play::{MACHINE_LINE_COLOR, MACHINE_LINE_THICK_M};
use ow_math::{DVec3, Transform, Vec3};
use ow_props::MachinePart;
use ow_session::ReplicatedEntity;
use ow_vehicles::{JOINTS, MachineKind, ToldJoints, hangs_from, links};
use std::f64::consts::{PI, TAU};

/// What the arm of a tower crane is painted, as linear red, green, blue and alpha.
pub(crate) const TOWER_CRANE_COLOR: [f32; 4] = [0.76, 0.42, 0.02, 1.0];
/// How soon a part is where the last word of it has it, in seconds.
const FOLLOWS_S: f64 = 0.06;
/// How much farther back the camera is than behind a car, and how far over the hook it looks,
/// in metres.
const QUAY_CRANE_BACK_M: f64 = 4.0;
const TOWER_CRANE_BACK_M: f64 = 11.0;
const HOOK_OVER_M: f64 = 0.4;
/// How far the upper end of a line may be from where the arm is drawn, in metres.
const FROM_TOP_M: f64 = 1.0;
/// What is this far from there has been put there, in metres or radians.
const PUT_THERE: f64 = 3.0;
/// How large a part is drawn that is not to be seen.
const UNSEEN: f32 = 1e-4;

/// The part of a machine that stands on the ground, and those that move, in the order of
/// [`links`].
fn parts(kind: MachineKind) -> (MachinePart, &'static [MachinePart]) {
    use MachinePart as Part;
    match kind {
        MachineKind::Forklift => (
            Part::ForkliftBody,
            &[Part::ForkliftMast, Part::ForkliftForks],
        ),
        MachineKind::PalletTruck => (Part::PalletTruckBody, &[Part::PalletTruckForks]),
        MachineKind::Digger => (
            Part::DiggerTracks,
            &[
                Part::DiggerCab,
                Part::DiggerBoom,
                Part::DiggerStick,
                Part::DiggerBucket,
            ],
        ),
        MachineKind::QuayCrane => (
            Part::QuayCraneColumn,
            &[
                Part::QuayCraneArm,
                Part::QuayCraneEnd,
                Part::Line,
                Part::Hook,
            ],
        ),
        MachineKind::TowerCrane => (
            Part::TowerCraneControls,
            &[
                Part::TowerCraneArm,
                Part::TowerCraneTrolley,
                Part::Line,
                Part::Hook,
            ],
        ),
    }
}

/// The part of a machine that stands on the ground.
pub(crate) fn standing_part(kind: MachineKind) -> MachinePart {
    parts(kind).0
}

/// How the joints of a machine are drawn, which follow what was told of them last.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Drawn([f64; JOINTS]);

impl Drawn {
    pub(crate) fn at(told: ToldJoints) -> Self {
        Self(told.joints())
    }

    /// The same `since_s` seconds later.
    pub(crate) fn moved(self, kind: MachineKind, told: ToldJoints, since_s: f64) -> Self {
        let to = told.joints();
        let share = 1.0 - (-since_s.max(0.0) / FOLLOWS_S).exp();
        let mut joints = self.0;
        for (number, (at, to)) in joints.iter_mut().zip(to).enumerate() {
            let turns = number == 0 && !kind.has_forks();
            let off = if turns {
                (to - *at + PI).rem_euclid(TAU) - PI
            } else {
                to - *at
            };
            // The line of a crane is less than nothing long while something hangs there.
            let other = number == 2 && (to > 0.0) != (*at > 0.0);
            *at = if other || off.abs() > PUT_THERE {
                to
            } else {
                *at + off * share
            };
        }
        Self(joints)
    }

    /// Every part that moves and where it is from the middle of the machine on the ground.
    pub(crate) fn parts(self, kind: MachineKind) -> Vec<(MachinePart, Transform)> {
        let (_, moving) = parts(kind);
        let on = links(kind, &self.0);
        // The first link of most is what stands on the ground.
        let skips = usize::from(kind != MachineKind::TowerCrane);
        moving
            .iter()
            .zip(on.iter().skip(skips))
            .map(|(part, link)| {
                let at = match link {
                    Some(link) => Transform {
                        translation: link.at_m.as_dvec3(),
                        rotation: link.turn,
                        scale: Vec3::new(1.0, link.long, 1.0),
                    },
                    None => Transform {
                        scale: Vec3::splat(UNSEEN),
                        ..Transform::IDENTITY
                    },
                };
                (*part, at)
            })
            .collect()
    }
}

/// What somebody looks at who works a machine.
pub(crate) struct Watched {
    /// Where it is.
    pub(crate) at: Transform,
    /// How much farther back from there the camera is, in metres.
    pub(crate) back_m: f64,
    /// Where a line with nothing on it hangs from, in Earth-centred metres: a roof on the way
    /// down hides the rest of it.
    pub(crate) bare_from: Option<DVec3>,
}

/// Where somebody looks who works a machine: at the hook of a crane, which is far from where they stand. Of all there is, the
/// line that something hangs on says where the hook is then: the load may be held back.
pub(crate) fn watched(entity: &ReplicatedEntity, all: &[ReplicatedEntity]) -> Option<Watched> {
    let (kind, told) = machine_of(entity)?;
    let back_m = match kind {
        MachineKind::QuayCrane => QUAY_CRANE_BACK_M,
        MachineKind::TowerCrane => TOWER_CRANE_BACK_M,
        _ => return None,
    };
    let joints = told.joints();
    let from = hangs_from(kind, &joints)?;
    let at = &entity.transform;
    let world = |local: DVec3| at.translation + (at.rotation * local.as_vec3()).as_dvec3();
    let top = world(from);
    let straight = world(from - DVec3::Y * (joints[2].abs() - HOOK_OVER_M).max(0.0));
    let load = (all.iter()).find_map(|line| end_of_line(line, top));
    let hook = load.map_or(straight, |end| {
        end + (top - end).normalize_or(DVec3::Y) * HOOK_OVER_M
    });
    Some(Watched {
        at: Transform {
            translation: hook,
            ..*at
        },
        back_m,
        bare_from: load.is_none().then_some(top),
    })
}

/// The lower end of a line that hangs from `top`, if that is what an entity is.
fn end_of_line(entity: &ReplicatedEntity, top: DVec3) -> Option<DVec3> {
    let ow_session::Appearance::Primitive { size, color, .. } = entity.appearance else {
        return None;
    };
    let is_line = size.x == MACHINE_LINE_THICK_M && color == MACHINE_LINE_COLOR;
    let long_m = f64::from(entity.transform.scale.z);
    let half = entity.transform.translation - top;
    let hangs = (half.length() - long_m * 0.5).abs() < FROM_TOP_M;
    (is_line && hangs).then(|| top + half * 2.0)
}

/// Whether two looks are of the same machine, however its joints stand.
pub(crate) fn is_same(a: &ow_session::Appearance, b: &ow_session::Appearance) -> bool {
    use ow_session::Appearance::Machine;
    match (a, b) {
        (
            Machine { kind, color, .. },
            Machine {
                kind: other,
                color: painted,
                ..
            },
        ) => kind == other && color == painted,
        _ => false,
    }
}

/// The machine an entity is, and how its joints stand.
pub(crate) fn machine_of(entity: &ReplicatedEntity) -> Option<(MachineKind, ToldJoints)> {
    match entity.appearance {
        ow_session::Appearance::Machine { kind, joints, .. } => Some((kind, joints)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_vehicles::Machine;

    #[test]
    fn every_machine_has_a_part_for_each_link() {
        for kind in MachineKind::ALL {
            let machine = Machine::at_rest(kind, 0.0, 30.0);
            let drawn = Drawn::at(machine.told(false));
            let count = links(kind, &machine.joints).iter().flatten().count();
            let whole = drawn.parts(kind).len() + usize::from(kind != MachineKind::TowerCrane);
            assert_eq!(whole, count, "{kind:?}");
            let seen = drawn.parts(kind).iter().all(|(_, at)| at.scale.x == 1.0);
            assert!(seen, "{kind:?}");
        }
    }

    #[test]
    fn an_arm_goes_the_short_way_round_and_the_line_goes_when_something_hangs_there() {
        let mut machine = Machine::at_rest(MachineKind::TowerCrane, 0.0, 30.0);
        machine.joints[0] = 3.1;
        let drawn = Drawn::at(machine.told(false));
        machine.joints[0] = -3.1;
        let on = drawn.moved(machine.kind, machine.told(true), 0.02);
        assert!(on.0[0] > 3.1, "{:?}", on.0);
        let hidden = on.parts(machine.kind);
        assert!(hidden[2].1.scale.x < 0.01 && hidden[3].1.scale.x < 0.01);
    }
}
