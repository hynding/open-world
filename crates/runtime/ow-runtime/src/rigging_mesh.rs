//! What a pilot lets down from an aeroplane: the flaps behind its wing and the legs of its
//! wheels, each drawn apart so that it moves.

use crate::apart::Marks;
use crate::car_mesh::push_line;
use crate::jet_mesh;
use crate::plane_mesh::{self, push_wing};
use crate::primitives::{push_wheel, shade};
use ow_math::{Quat, Transform, Vec3};
use ow_port_render::MeshData;
use ow_session::{Dents, Rigged, StandIn};
use ow_vehicles::{Held, plane_part};
use std::f32::consts::FRAC_PI_2;

const LEG: [f32; 4] = [0.68, 0.69, 0.7, 1.0];
const TYRE: [f32; 4] = [0.05, 0.05, 0.055, 1.0];
/// How far flaps turn down when they are all the way out, in radians.
const FLAPS_TURN_RAD: f32 = 0.7;
/// How far down the first notch has flaps, as a share.
const FIRST_NOTCH: f32 = 0.4;
/// How long flaps take to come all the way out, and wheels, in seconds, as they are drawn.
const FLAPS_MOVE_S: f32 = 5.0;
const WHEELS_MOVE_S: f32 = 6.0;
/// Less than this far out, as a share, they are out of sight.
const HIDDEN_BELOW: f32 = 0.03;

/// One leg of a jet with its wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Leg {
    Left,
    Right,
    Nose,
}

/// A part of an aeroplane that its pilot moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum RigPart {
    Leg(Leg),
    /// A flap of a jet, and whether it is the right one.
    JetFlap(bool),
    /// The same of a light aeroplane.
    Flap(bool),
}

/// How far out the flaps and the wheels are drawn, 0 to 1 each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Out {
    flaps: f32,
    wheels: f32,
}

impl Leg {
    const ALL: [Self; 3] = [Self::Left, Self::Right, Self::Nose];

    fn number(self) -> usize {
        match self {
            Self::Left => plane_part::LEFT_GEAR,
            Self::Right => plane_part::RIGHT_GEAR,
            Self::Nose => plane_part::NOSE_GEAR,
        }
    }

    /// Where it is hinged, in metres from the balance point.
    fn hinge(self) -> Vec3 {
        match self {
            Self::Left => Vec3::new(-1.75, -0.46, 0.65),
            Self::Right => Vec3::new(1.75, -0.46, 0.65),
            Self::Nose => Vec3::new(0.0, -0.3, -5.0),
        }
    }

    /// How it is turned when it is so far out: the main legs fold in under the body, and the
    /// one at the nose forward.
    fn turned(self, out: f32) -> Quat {
        let folded = (1.0 - out.clamp(0.0, 1.0)) * FRAC_PI_2;
        match self {
            Self::Left => Quat::from_rotation_z(folded),
            Self::Right => Quat::from_rotation_z(-folded),
            Self::Nose => Quat::from_rotation_x(folded),
        }
    }

    /// Adds it, hinged at `hinge` and down to `floor`.
    fn push(self, mesh: &mut MeshData, hinge: Vec3, floor: f32) {
        let (radius, width) = match self {
            Self::Nose => (0.2, 0.13),
            _ => (0.29, 0.19),
        };
        let hub = Vec3::new(hinge.x, floor + radius, hinge.z);
        // Beside the wheel, on the side that lies lower once it has folded.
        let aside = Vec3::X * if self == Self::Right { -0.16 } else { 0.16 };
        push_line(mesh, 0.1, (hinge, hub + aside + Vec3::Y * 0.1), LEG);
        push_line(mesh, 0.06, (hub + aside + Vec3::Y * 0.1, hub), LEG);
        push_wheel(mesh, hub, radius, width, TYRE);
        push_wheel(mesh, hub, radius * 0.5, width + 0.02, LEG);
    }
}

/// Adds the legs of a jet, down to `floor`, and marks them.
pub(crate) fn push_jet_legs(mesh: &mut MeshData, floor: f32, marks: &mut Marks) {
    for leg in Leg::ALL {
        let from = mesh.positions.len();
        leg.push(mesh, leg.hinge(), floor);
        marks.mark(leg.number(), from, mesh);
    }
}

impl RigPart {
    /// Its mesh about its hinge. Legs stand `drop` metres under the balance point.
    pub(crate) fn mesh(self, color: [f32; 4], drop: f32) -> MeshData {
        let mut mesh = MeshData::default();
        let (right, span, rise, chord) = match self {
            Self::Leg(leg) => {
                leg.push(&mut mesh, Vec3::ZERO, -drop - leg.hinge().y);
                return mesh;
            }
            Self::JetFlap(right) => (right, 2.8, 0.14, 0.58),
            Self::Flap(right) => (right, 2.3, 0.045, 0.36),
        };
        let side = if right { 1.0 } else { -1.0 };
        push_wing(
            &mut mesh,
            [Vec3::ZERO, Vec3::new(0.0, 0.0, chord)],
            [
                Vec3::new(side * span, rise, 0.0),
                Vec3::new(side * span, rise, chord * 0.94),
            ],
            Vec3::new(0.0, 0.05, 0.0),
            shade(color, 0.92),
        );
        mesh
    }

    /// Where its hinge is, in metres from the balance point, and how it is turned.
    fn placed(self, out: Out) -> Transform {
        let side = |right: bool| if right { 1.0 } else { -1.0 };
        let (hinge, turned) = match self {
            Self::Leg(leg) => (leg.hinge(), leg.turned(out.wheels)),
            Self::JetFlap(right) => (
                Vec3::new(side(right) * 1.0, -0.56, 0.8),
                Quat::from_rotation_x(out.flaps * FLAPS_TURN_RAD),
            ),
            Self::Flap(right) => (
                Vec3::new(side(right) * 0.62, 0.95, -0.16),
                Quat::from_rotation_x(out.flaps * FLAPS_TURN_RAD),
            ),
        };
        Transform::from_translation(hinge.as_dvec3()).with_rotation(turned)
    }
}

/// Whether the pilot of such a figure moves something of it that is seen.
pub(crate) fn is_rigged(kind: StandIn) -> bool {
    matches!(
        kind,
        StandIn::Plane | StandIn::TroubledPlane | StandIn::Seaplane | StandIn::Jet
    )
}

/// Whether the legs of a jet are drawn apart: not where one has come loose or is gone, for then
/// they are drawn with the rest of it.
fn folds(kind: StandIn, dents: Dents) -> bool {
    let holds = |leg: Leg| dents.parts().held(leg.number()) == Held::Fast;
    kind == StandIn::Jet && Leg::ALL.into_iter().all(holds)
}

/// What the rest of it is drawn by, without what moves.
pub(crate) fn without(kind: StandIn, dents: Dents) -> Dents {
    dents.with_rigged(Rigged {
        wheels_up: folds(kind, dents),
        ..Rigged::default()
    })
}

impl Out {
    /// As the levers are, with everything at rest.
    pub(crate) fn at_rest(rigged: Rigged) -> Self {
        Self {
            flaps: match rigged.flaps {
                0 => 0.0,
                1 => FIRST_NOTCH,
                _ => 1.0,
            },
            wheels: f32::from(u8::from(!rigged.wheels_up)),
        }
    }

    /// As everything is `since_s` seconds later, when the levers are so.
    pub(crate) fn moved(self, rigged: Rigged, since_s: f32) -> Self {
        let to = Self::at_rest(rigged);
        let on = |from: f32, to: f32, whole_s: f32| {
            let most = (since_s / whole_s).max(0.0);
            from + (to - from).clamp(-most, most)
        };
        Self {
            flaps: on(self.flaps, to.flaps, FLAPS_MOVE_S),
            wheels: on(self.wheels, to.wheels, WHEELS_MOVE_S),
        }
    }
}

/// The moving parts of an aeroplane of `size` that are out of sight no longer, and where each
/// is from its balance point.
pub(crate) fn rig_parts(
    kind: StandIn,
    size: Vec3,
    dents: Dents,
    out: Out,
) -> Vec<(RigPart, Transform)> {
    let is_jet = kind == StandIn::Jet;
    let drawn_at = if is_jet {
        jet_mesh::DRAWN_AT
    } else {
        plane_mesh::DRAWN_AT
    };
    let scale = Vec3::new(size.x / drawn_at.0, 1.0, size.z / drawn_at.1);
    let mut parts = Vec::new();
    if folds(kind, dents) && out.wheels > HIDDEN_BELOW {
        parts.extend(Leg::ALL.map(RigPart::Leg));
    }
    if out.flaps > HIDDEN_BELOW {
        parts.extend([false, true].map(|right| {
            if is_jet {
                RigPart::JetFlap(right)
            } else {
                RigPart::Flap(right)
            }
        }));
    }
    parts
        .into_iter()
        .map(|part| {
            let mut at = part.placed(out);
            let place = at.translation.as_vec3();
            at.translation = Vec3::new(place.x * scale.x, place.y, place.z * scale.z).as_dvec3();
            // Wheels stay round.
            if !matches!(part, RigPart::Leg(_)) {
                at.scale = scale;
            }
            (part, at)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const JET_M: Vec3 = Vec3::new(14.0, 4.3, 14.4);

    /// The lowest place of the moving parts of a jet whose wheels are at -1.5 m, in metres.
    fn lowest(rigged: Rigged) -> f32 {
        let parts = rig_parts(StandIn::Jet, JET_M, Dents::NONE, Out::at_rest(rigged));
        let places = parts.iter().flat_map(|(part, at)| {
            let mesh = part.mesh([1.0; 4], 1.5);
            let on = move |place: [f32; 3]| {
                at.translation.as_vec3() + at.rotation.rotate(Vec3::from_array(place))
            };
            mesh.positions.into_iter().map(on).collect::<Vec<_>>()
        });
        places.map(|place| place.y).fold(0.0, f32::min)
    }

    #[test]
    fn wheels_reach_the_ground_and_are_gone_when_they_are_up() {
        let down = Rigged::default();
        assert!((lowest(down) + 1.5).abs() < 0.03, "{}", lowest(down));
        let up = Rigged {
            wheels_up: true,
            ..down
        };
        assert_eq!(lowest(up), 0.0);
        // Flaps turn down.
        let flaps = Rigged { flaps: 2, ..up };
        assert!((-1.1..-0.8).contains(&lowest(flaps)), "{}", lowest(flaps));
    }

    #[test]
    fn they_take_their_time() {
        let up = Rigged {
            wheels_up: true,
            ..Rigged::default()
        };
        let half = Out::at_rest(Rigged::default()).moved(up, 3.0);
        assert_eq!(half.wheels, 0.5);
        assert_eq!(half.moved(up, 30.0), Out::at_rest(up));
        assert_eq!(half.moved(Rigged::default(), 3.0).wheels, 1.0);
    }

    #[test]
    fn a_leg_that_is_loose_is_drawn_with_the_rest() {
        let parts = ow_vehicles::Parts::WHOLE.with(plane_part::LEFT_GEAR, Held::Loose);
        let dents = Dents::NONE.with_parts(parts);
        let out = Out::at_rest(Rigged::default());
        assert!(rig_parts(StandIn::Jet, JET_M, dents, out).is_empty());
        assert!(!without(StandIn::Jet, dents).rigged().wheels_up);
        assert!(without(StandIn::Jet, Dents::NONE).rigged().wheels_up);
    }
}
