//! The parts of machines that somebody works: each moves by itself.

use crate::models::working;
use crate::solid::{Color, Solid};

/// How far behind the middle of the whole model of a small digger and of a crane on a quay the
/// middle of their foot is, about which they turn, in metres.
pub const DIGGER_BACK_M: f32 = 0.5;
/// See [`DIGGER_BACK_M`].
pub const QUAY_CRANE_BACK_M: f32 = 1.05;

macro_rules! machine_parts {
    ($($(#[$doc:meta])* $name:ident $make:ident;)*) => {
        /// One part of a machine. Its origin is the pin it turns about or the middle of the
        /// machine on the ground, and -Z is ahead.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum MachinePart { $($(#[$doc])* $name,)* }

        impl MachinePart {
            /// Every one of them.
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            /// Builds it as large as it is, in the main colour of its machine.
            pub fn solid(self, color: Color) -> Solid {
                let mut solid = Solid::new();
                match self { $(Self::$name => working::$make(&mut solid, color),)* }
                solid
            }
        }
    };
}

machine_parts! {
    /// A forklift without what goes up.
    ForkliftBody forklift_body;
    /// The inner half of its mast.
    ForkliftMast forklift_mast;
    /// Its forks.
    ForkliftForks forklift_forks;
    /// A pallet truck without its forks.
    PalletTruckBody pallet_truck_body;
    /// Its forks.
    PalletTruckForks pallet_truck_forks;
    /// The tracks of a digger.
    DiggerTracks digger_tracks;
    /// What turns on them.
    DiggerCab digger_cab;
    /// The half of its arm next to the cab.
    DiggerBoom digger_boom;
    /// The half the bucket hangs on.
    DiggerStick digger_stick;
    /// Its bucket.
    DiggerBucket digger_bucket;
    /// The foot and the column of a crane on a quay.
    QuayCraneColumn quay_crane_column;
    /// Its arm.
    QuayCraneArm quay_crane_arm;
    /// What slides out of that.
    QuayCraneEnd quay_crane_end;
    /// A metre of line, down from its upper end.
    Line line;
    /// A hook.
    Hook hook;
    /// The stand with the levers of a tower crane.
    TowerCraneControls tower_crane_controls;
    /// The arm of a tower crane.
    TowerCraneArm tower_crane_arm;
    /// What runs along it.
    TowerCraneTrolley tower_crane_trolley;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Prop;

    #[test]
    fn every_part_is_closed_and_light_enough() {
        for part in MachinePart::ALL {
            let solid = part.solid([0.5, 0.4, 0.1, 1.0]);
            assert!(solid.volume_m3() > 0.0, "{part:?}");
            assert!(
                (1..4_000).contains(&solid.triangle_count()),
                "{part:?}: {}",
                solid.triangle_count()
            );
        }
    }

    #[test]
    fn a_machine_that_is_worked_stands_where_the_one_on_the_map_stood() {
        // The model of the map is moved so that its middle is over its place.
        for (prop, parts, back_m) in [
            (
                Prop::MiniDigger,
                vec![MachinePart::DiggerTracks],
                crate::DIGGER_BACK_M,
            ),
            (
                Prop::QuayCrane,
                vec![MachinePart::QuayCraneColumn],
                crate::QUAY_CRANE_BACK_M,
            ),
        ] {
            let (_, high) = prop.solid([0.5, 0.4, 0.1, 1.0]).bounds();
            let ends = parts
                .iter()
                .map(|part| part.solid([0.5, 0.4, 0.1, 1.0]).bounds().1.z)
                .fold(f32::MIN, f32::max);
            assert!(
                (high.z - ends - back_m).abs() < 0.06,
                "{prop:?}: {}",
                high.z - ends
            );
        }
    }
}
