//! Things made of parts.
//!
//! An [`Assembly`] is a tree of [`Part`]s, each made of a few simple
//! [`Piece`]s and joined to the part it hangs on by a [`Connection`]:
//! fixed, turning on an axle, sliding along a rail, or hanging free. How
//! far each joint has moved is one number, so a whole machine is posed by
//! a handful of them, and every computer that knows the numbers sees the
//! same machine.
//!
//! [`BigWheel`] is the first machine: a fairground wheel, turned by a
//! motor that needs power, that stops to let people on and off. The power
//! comes from the [`Mains`], which can be cut.

mod assembly;
mod power;
mod wheel;

pub use assembly::{Assembly, AssemblyError, Connection, Part, Piece, PieceShape, Placed};
pub use power::{Mains, PowerRules};
pub use wheel::{BigWheel, WheelRules, WheelShape, WheelState};
