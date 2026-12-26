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
//!
//! A [`Track`] is a closed run of rails that a [`Train`] goes round. How
//! fast it goes at each place follows from the shape of the track, so where
//! the train is depends on the time alone. A [`Carousel`] turns by the time
//! alone too, and a [`Ride`] is either. [`lettering`] writes words in
//! pieces, for signs.

mod assembly;
mod carousel;
mod escalator;
mod lettering;
mod lift;
mod power;
mod ride;
mod signal;
mod track;
mod wheel;

pub use assembly::{Assembly, AssemblyError, Connection, Part, Piece, PieceShape, Placed};
pub use carousel::{Carousel, CarouselError, CarouselShape, Mount};
pub use escalator::EscalatorRules;
pub use lettering::{lettering, lettering_width_m};
pub use lift::{LiftRules, lift_share};
pub use power::{Mains, PowerRules};
pub use ride::{Ride, RideRun, TrainRules};
pub use signal::{Masts, SignalRules};
pub use track::{Bearing, Track, TrackError, TrackLook, TrackShape, Train};
pub use wheel::{BigWheel, WheelRules, WheelShape, WheelState};
