//! Joints that hold two bodies together.

use crate::BodyId;
use ow_math::Vec3;

/// How a joint lets the second body turn against the first.
///
/// Every angle is zero when the two bodies are turned the same way in the
/// world, so bodies made in line with each other are joined at rest. Angles
/// are right-handed about the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JointKind {
    /// A ball in a socket, as a shoulder or a hip: the second body swings
    /// and twists about the first within limits.
    Ball {
        /// The axis the second body twists about and swings away from, in
        /// both bodies' own axes. It need not be unit length.
        axis: Vec3,
        /// The furthest the axis may lean from rest, in radians, 0 to pi.
        swing_rad: f32,
        /// The furthest the body may twist either way, in radians, 0 to pi.
        twist_rad: f32,
    },
    /// A hinge, as a knee, an elbow or a door.
    Hinge {
        /// The axis of the hinge, in both bodies' own axes. It need not be
        /// unit length.
        axis: Vec3,
        /// The least the second body may be turned, in radians, from -pi.
        least_rad: f32,
        /// The most it may be turned, in radians, to pi.
        most_rad: f32,
    },
}

/// Two bodies to join. The two do not collide with each other while joined.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointDesc {
    /// The body the other is measured against.
    pub first: BodyId,
    /// The body that turns.
    pub second: BodyId,
    /// Where the joint is on the first body, from its origin, in metres.
    pub first_anchor_m: Vec3,
    /// Where the joint is on the second body, from its origin, in metres.
    pub second_anchor_m: Vec3,
    /// How the second body may turn.
    pub kind: JointKind,
}

impl JointDesc {
    /// Says what is wrong with the description, if anything is: a number
    /// that is not finite, an axis with no length, a body joined to itself
    /// or limits out of order. Adapters refuse what this refuses.
    pub fn problem(&self) -> Option<&'static str> {
        const HALF_TURN: f32 = std::f32::consts::PI + 1.0e-4;
        if self.first == self.second {
            return Some("a body cannot be joined to itself");
        }
        if !self.first_anchor_m.is_finite() || !self.second_anchor_m.is_finite() {
            return Some("a joint's anchor is not finite");
        }
        let (axis, in_order) = match self.kind {
            JointKind::Ball {
                axis,
                swing_rad,
                twist_rad,
            } => (
                axis,
                (0.0..=HALF_TURN).contains(&swing_rad) && (0.0..=HALF_TURN).contains(&twist_rad),
            ),
            JointKind::Hinge {
                axis,
                least_rad,
                most_rad,
            } => (
                axis,
                least_rad >= -HALF_TURN && most_rad <= HALF_TURN && least_rad <= most_rad,
            ),
        };
        if !axis.is_finite() || axis.try_normalize().is_none() {
            return Some("a joint's axis has no direction");
        }
        (!in_order).then_some("a joint's limits are out of range or out of order")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knee(least_rad: f32, most_rad: f32) -> JointDesc {
        JointDesc {
            first: BodyId(1),
            second: BodyId(2),
            first_anchor_m: Vec3::ZERO,
            second_anchor_m: Vec3::Y,
            kind: JointKind::Hinge {
                axis: Vec3::X,
                least_rad,
                most_rad,
            },
        }
    }

    #[test]
    fn a_joint_that_makes_no_sense_is_named() {
        assert_eq!(knee(0.0, 2.0).problem(), None);
        assert!(knee(2.0, 0.0).problem().is_some());
        assert!(knee(f32::NAN, 1.0).problem().is_some());
        let same = JointDesc {
            second: BodyId(1),
            ..knee(0.0, 1.0)
        };
        assert!(same.problem().is_some());
        let pointless = JointDesc {
            kind: JointKind::Ball {
                axis: Vec3::ZERO,
                swing_rad: 1.0,
                twist_rad: 1.0,
            },
            ..knee(0.0, 1.0)
        };
        assert!(pointless.problem().is_some());
    }
}
