//! How vehicles move.
//!
//! A vehicle here is a set of rules (its mass, its engine, its tyres) and a
//! model that turns the driver's controls and the state of the body into
//! forces. The model owns no physics: the runtime asks a physics adapter
//! where each wheel meets the ground, hands the answers to the model, and
//! applies the forces it returns. Handling is therefore the same on every
//! physics adapter.
//!
//! The car is a body the physics adapter moves, steered by forces. The
//! boats, the submersible and the motorcycle are moved by their own
//! arithmetic along the water and the ground they are told about.
//!
//! A vehicle's own axes are X to the right, Y up and -Z forward, with the
//! origin at its balance point.

mod bike;
mod boat;
mod boot;
mod car;
mod dirt;
mod electric;
mod fuel;
mod ground;
mod hitch;
mod horse;
mod jet_ski;
mod kayak;
mod kind;
mod machine;
mod paddleboard;
mod parts;
mod sail;
mod stunt;
mod sub;
mod tune;
mod tyre;
mod windsurfer;

pub use bike::{
    BicycleRules, Bike, BikeControls, BikeRules, DirtBikeRules, DockRules, ScooterRules,
    SkateRules, SkateboardRules,
};
pub use boat::{Boat, BoatControls, BoatRules};
pub use boot::BootRules;
pub use car::{Car, CarControls, CarForce, CarRules, CarView, WHEELS, WheelContact};
pub use dirt::{DirtRules, dirt_of_paint, is_dirty, paint_strength};
pub use electric::ElectricRules;
pub use fuel::FuelRules;
pub use ground::{Footing, GroundRules};
pub use hitch::{
    Aboard, CARRIER_BED_FROM, CARRIER_BED_UP_M, DRAWBAR_M, FORK_M, HitchRules, Hung,
    TRAILER_BED_UP, TRAILER_BED_WIDE, draws,
};
pub use horse::{HorseRules, Leap, Pace};
pub use jet_ski::{JetSki, JetSkiRules};
pub use kayak::KayakRules;
pub use kind::{
    BOX_TRUCK_PAINTS, CAR_CARRIER_PAINTS, CarKind, GOLF_CART_PAINTS, SPORTS_PAINTS,
    TOW_TRUCK_PAINTS, TRAILER_PAINTS, VAN_PAINTS,
};
pub use machine::{
    JOINTS, Link, MOST_LINKS, Machine, MachineControls, MachineKind, MachineRules, ToldJoints,
    hangs_from, holds_at, links,
};
pub use paddleboard::{Paddleboard, PaddleboardRules};
pub use parts::{
    Build, Fixings, Handling, Held, MOST_PARTS, PartKind, PartRules, Parts, bike_part, boat_part,
    car_part, helicopter_part, plane_part,
};
pub use sail::{Dinghy, DinghyControls, DinghyRules, boom_rad};
pub use stunt::{Flight, Spill, StuntRules, Weight};
pub use sub::{Sub, SubControls, SubRules};
pub use tune::{FLAT, TUNED_PARTS, TuneRules, TuneStages, has_flat_tyres, with_tyres_flat};
pub use windsurfer::{Windsurfer, WindsurferRules};
