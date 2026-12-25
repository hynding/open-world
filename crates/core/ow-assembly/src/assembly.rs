//! Parts, the joints between them, and where they all are.

use ow_math::{Quat, Vec3};
use std::fmt;

/// The solid a piece is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PieceShape {
    /// A box, as large as the piece along each axis.
    Box,
    /// A round drum standing on its Y axis, as large as the piece along
    /// each axis.
    Drum {
        /// How wide the top is as a share of the bottom: 1 for a
        /// cylinder, 0 for a cone.
        top: f32,
    },
}

/// One solid of a part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// Which solid.
    pub shape: PieceShape,
    /// Where its middle is in the part, in metres.
    pub center: Vec3,
    /// How it is turned in the part.
    pub rotation: Quat,
    /// Its full size along its own axes, in metres.
    pub size: Vec3,
    /// Its colour as linear red, green, blue and alpha, each 0 to 1.
    pub color: [f32; 4],
    /// Whether it is a lamp, lit while the machine has power.
    pub lamp: bool,
}

impl Piece {
    /// A box that is not turned.
    pub const fn block(center: Vec3, size: Vec3, color: [f32; 4]) -> Self {
        Self {
            shape: PieceShape::Box,
            center,
            rotation: Quat::IDENTITY,
            size,
            color,
            lamp: false,
        }
    }

    /// A drum standing upright: `top` is how wide its top is as a share
    /// of its bottom.
    pub const fn drum(center: Vec3, size: Vec3, top: f32, color: [f32; 4]) -> Self {
        Self {
            shape: PieceShape::Drum { top },
            center,
            rotation: Quat::IDENTITY,
            size,
            color,
            lamp: false,
        }
    }

    /// The same piece turned about its middle.
    pub const fn turned(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    /// The same piece as a lamp.
    pub const fn lit(mut self) -> Self {
        self.lamp = true;
        self
    }
}

/// How a part is joined to the one it is on, and so how it can move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Connection {
    /// Welded, bolted or glued: it does not move.
    Fixed,
    /// Turns freely about an axis.
    Axle {
        /// The axis, a unit vector in the part it is on.
        axis: Vec3,
        /// Which of the machine's drives turns it; the drive's position
        /// is the angle in radians.
        drive: usize,
    },
    /// Turns about an axis between two stops.
    Hinge {
        /// The axis, a unit vector in the part it is on.
        axis: Vec3,
        /// The least and greatest angle, in radians.
        limits_rad: (f32, f32),
        /// Which of the machine's drives turns it.
        drive: usize,
    },
    /// Slides along a line between two stops.
    Slider {
        /// The line, a unit vector in the part it is on.
        axis: Vec3,
        /// The least and greatest distance, in metres.
        limits_m: (f32, f32),
        /// Which of the machine's drives moves it; the drive's position
        /// is the distance in metres.
        drive: usize,
    },
    /// Hangs from a pivot and stays level whatever it hangs on does.
    Hangs,
}

/// One part of an assembly.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// What it is called.
    pub name: String,
    /// The part it is joined to, by its place in the assembly's list, or
    /// `None` if it stands on the ground.
    pub on: Option<usize>,
    /// Where the joint is, in the part it is joined to, in metres.
    pub at: Vec3,
    /// How it is joined.
    pub connection: Connection,
    /// The solids it is made of, placed from the joint.
    pub pieces: Vec<Piece>,
}

/// Where a part is in its assembly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    /// Where its joint is, in metres from the assembly's origin.
    pub at: Vec3,
    /// How it is turned.
    pub rotation: Quat,
}

/// Why parts do not make an assembly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssemblyError {
    /// The part at this place in the list is joined to itself or to a
    /// part after it.
    OutOfOrder(usize),
}

impl fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfOrder(part) => {
                write!(f, "part {part} is joined to a part that is not before it")
            }
        }
    }
}

impl std::error::Error for AssemblyError {}

/// Parts joined into one thing.
///
/// Its own axes are right-handed with Y up and the origin on the ground
/// under it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Assembly {
    parts: Vec<Part>,
}

impl Assembly {
    /// Joins parts together. Every part must come after the one it is on.
    pub fn new(parts: Vec<Part>) -> Result<Self, AssemblyError> {
        match parts
            .iter()
            .enumerate()
            .position(|(index, part)| part.on.is_some_and(|on| on >= index))
        {
            Some(part) => Err(AssemblyError::OutOfOrder(part)),
            None => Ok(Self { parts }),
        }
    }

    /// The parts, each after the one it is on.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Where every part is when the machine's drives are at these
    /// positions. A drive that is not given is at zero, and a joint with
    /// stops goes no further than them.
    pub fn placed(&self, drives: &[f32]) -> Vec<Placed> {
        let drive = |index: usize| drives.get(index).copied().unwrap_or(0.0);
        let mut placed: Vec<Placed> = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            let on = part
                .on
                .and_then(|on| placed.get(on).copied())
                .unwrap_or(Placed {
                    at: Vec3::ZERO,
                    rotation: Quat::IDENTITY,
                });
            let mut at = part.at;
            let mut turned = on.rotation;
            match part.connection {
                Connection::Fixed => {}
                Connection::Axle { axis, drive: by } => {
                    turned = turned * Quat::from_axis_angle(axis, drive(by));
                }
                Connection::Hinge {
                    axis,
                    limits_rad: (least, most),
                    drive: by,
                } => {
                    let angle = drive(by).min(most).max(least);
                    turned = turned * Quat::from_axis_angle(axis, angle);
                }
                Connection::Slider {
                    axis,
                    limits_m: (least, most),
                    drive: by,
                } => at += axis * drive(by).min(most).max(least),
                Connection::Hangs => turned = Quat::IDENTITY,
            }
            placed.push(Placed {
                at: on.at + on.rotation.rotate(at),
                rotation: turned,
            });
        }
        placed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    fn part(on: Option<usize>, at: Vec3, connection: Connection) -> Part {
        Part {
            name: String::new(),
            on,
            at,
            connection,
            pieces: Vec::new(),
        }
    }

    #[test]
    fn a_part_moves_with_the_one_it_is_on() {
        let machine = Assembly::new(vec![
            part(
                None,
                Vec3::Y,
                Connection::Axle {
                    axis: Vec3::Z,
                    drive: 0,
                },
            ),
            part(Some(0), Vec3::X * 2.0, Connection::Fixed),
            part(Some(0), Vec3::X * 2.0, Connection::Hangs),
        ])
        .unwrap();
        let placed = machine.placed(&[FRAC_PI_2]);
        for index in [1, 2] {
            assert!((placed[index].at - Vec3::new(0.0, 3.0, 0.0)).length() < 1e-5);
        }
        let up = |index: usize| placed[index].rotation.rotate(Vec3::Y);
        assert!((up(1) + Vec3::X).length() < 1e-5, "{:?}", up(1));
        assert!((up(2) - Vec3::Y).length() < 1e-5, "{:?}", up(2));
    }

    #[test]
    fn hinges_and_sliders_stop_at_their_stops() {
        let machine = Assembly::new(vec![
            part(
                None,
                Vec3::ZERO,
                Connection::Slider {
                    axis: Vec3::X,
                    limits_m: (0.0, 0.5),
                    drive: 0,
                },
            ),
            part(
                None,
                Vec3::ZERO,
                Connection::Hinge {
                    axis: Vec3::Y,
                    limits_rad: (0.0, FRAC_PI_2),
                    drive: 1,
                },
            ),
        ])
        .unwrap();
        let placed = machine.placed(&[9.0, -3.0]);
        assert_eq!(placed[0].at, Vec3::X * 0.5);
        assert!((placed[1].rotation.rotate(Vec3::X) - Vec3::X).length() < 1e-6);
        // A drive nobody gave is at rest.
        assert_eq!(machine.placed(&[])[0].at, Vec3::ZERO);
    }

    #[test]
    fn a_part_on_a_later_one_is_refused() {
        let parts = vec![part(Some(0), Vec3::ZERO, Connection::Fixed)];
        assert_eq!(Assembly::new(parts), Err(AssemblyError::OutOfOrder(0)));
    }
}
