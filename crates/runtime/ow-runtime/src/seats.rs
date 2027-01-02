//! Where people sit on what is open to view: a boat, a dinghy, a motorcycle
//! or a bicycle, and where they stand on a scooter or a skateboard.

use crate::bike_mesh::{SCOOTER_BELOW_M, SCOOTER_DECK_UP_M, SKATEBOARD_BELOW_M, SKATES_BELOW_M};
use crate::golf_cart_mesh::{BENCH_ASIDE, BENCH_BACK, BENCH_UP};
use crate::horse_mesh::{HORSE_SEAT_AHEAD_SHARE, HORSE_SEAT_UP_SHARE};
use crate::kayak_mesh::{HOLLOW_UP, SEAT_BACK};
use crate::wind_board_mesh::sailor_on_board;
use ow_math::{Quat, Transform, Vec3};
use ow_session::StandIn;
use ow_vehicles::{CarKind, JOINTS, MachineKind};
use std::f32::consts::FRAC_PI_2;

/// The hips of whoever drives a forklift, over the ground and behind its middle, in metres.
const FORKLIFT_SEAT_UP_M: f32 = 1.04;
const FORKLIFT_SEAT_BACK_M: f32 = 0.3;
/// The same of whoever drives a digger, to the right, up and back.
const DIGGER_SEAT_M: Vec3 = Vec3::new(-0.12, 1.07, 0.1);
/// How far behind the middle of each of these somebody stands who works it, in metres.
const PALLET_TRUCK_STANDS_BACK_M: f32 = 0.85;
const QUAY_CRANE_STANDS_BACK_M: f32 = 1.3;
const TOWER_CRANE_STANDS_BACK_M: f32 = 1.7;
/// How high the hips of someone who sits are over their feet, in metres.
const HIPS_UP_M: f32 = 0.46;
/// How far from a seat someone still counts as sitting on it, in metres.
const ON_IT_M: f32 = 0.35;
/// How high the hips of someone on the bench of a golf cart are over it, in metres.
const ON_BENCH_M: f32 = 0.08;
/// How high the middle of a thigh is over what it lies on, in metres.
const THIGH_THICK_M: f32 = 0.11;
/// How far a dinghy heels before its helm is all the way out on the high
/// side, in radians.
const FULLY_OUT_AT_RAD: f32 = 0.08;

/// How high the saddle of a motorcycle or bicycle is, as a share of its
/// height.
pub(crate) const SADDLE_UP_SHARE: f32 = 0.51;
/// How high the floor of a motor boat is, as a share of its height.
pub(crate) const DECK_UP_SHARE: f32 = 0.625;
/// How wide the cabin of a helicopter is, as a share of its length.
const HELICOPTER_WIDE_SHARE: f32 = 0.155;
/// The seats of a motor boat: how far to starboard as a share of its width,
/// and how far behind the middle as a share of its length. The helm is first.
pub(crate) const BOAT_SEATS: [(f32, f32); 4] = ow_built::OpenBoat::SEATS;
/// How far behind its middle people sit on a motorcycle, as shares of its
/// length, whoever steers first.
const SADDLE_BACK_SHARES: [f32; 2] = [0.1, 0.27];
/// The same for a jet ski.
const SKI_BACK_SHARES: [f32; 2] = [0.06, 0.24];
/// How far behind the middle of a paddleboard one stands, as a share of its length.
const PADDLES_BACK_SHARE: f32 = 0.03;
/// How far behind the middle of a scooter whoever rides it stands, in metres.
const SCOOTER_BACK_M: f32 = 0.05;
/// How far behind its middle the helm of a dinghy sits, as a share of its
/// length.
const HELM_BACK_SHARE: f32 = 0.24;

/// The body of an aircraft of `size` that stands `ground_drop` over the ground, as a box: its
/// middle from the origin and its size, in metres.
pub(crate) fn aircraft_body(kind: StandIn, size: Vec3, ground_drop: f32) -> (Vec3, Vec3) {
    let (tall, long) = (size.y, size.z);
    match kind {
        StandIn::Helicopter => (
            Vec3::new(0.0, tall * 0.45 - ground_drop, long * -0.04),
            Vec3::new(long * HELICOPTER_WIDE_SHARE, tall * 0.6, long * 0.32),
        ),
        StandIn::HeavyHelicopter | StandIn::HeavyHelicopterRunning => {
            crate::heavy_helicopter_mesh::body(size, ground_drop)
        }
        StandIn::Jet => crate::jet_mesh::body(size),
        // Of a light aeroplane there is one, and it is drawn in metres.
        _ => (Vec3::new(0.0, 0.2, -0.9), Vec3::new(0.95, 1.3, 6.0)),
    }
}

/// Where the feet of whoever sits on seat `number` of a figure of `size` are,
/// from its origin, and how they are turned. Seat 0 is whoever steers.
/// `heel_rad` is how far it leans to starboard, and for a windsurfing board how far its boom is
/// out on that side. Nothing where people are out
/// of sight inside, and past the last seat.
pub(crate) fn seat(
    kind: StandIn,
    size: Vec3,
    ground_drop: f32,
    number: usize,
    heel_rad: f32,
) -> Option<Transform> {
    let (hips, turned_rad) = match kind {
        StandIn::Boat => {
            let (aside, back) = *BOAT_SEATS.get(number)?;
            let hips = size.y * DECK_UP_SHARE + HIPS_UP_M;
            (Vec3::new(aside * size.x, hips, back * size.z), 0.0)
        }
        // Side by side on the bench of a golf cart, whoever drives on the left.
        StandIn::Car if CarKind::of_size(size) == CarKind::GolfCart && number < 2 => {
            let aside = if number == 0 { -1.0 } else { 1.0 } * BENCH_ASIDE * size.x;
            let hips = size.y * BENCH_UP + ON_BENCH_M;
            (Vec3::new(aside, hips, BENCH_BACK * size.z), 0.0)
        }
        StandIn::JetSki => {
            let back = *SKI_BACK_SHARES.get(number)?;
            (Vec3::new(0.0, size.y, back * size.z), 0.0)
        }
        // Standing a little behind the middle of the board.
        StandIn::Paddleboard if number == 0 => {
            let back_m = PADDLES_BACK_SHARE * size.z;
            (Vec3::new(0.0, size.y + HIPS_UP_M, back_m), 0.0)
        }
        // In the hollow of a kayak, the legs out ahead.
        StandIn::Kayak if number == 0 => {
            let hips = size.y * HOLLOW_UP + THIGH_THICK_M;
            (Vec3::new(0.0, hips, SEAT_BACK * size.z), 0.0)
        }
        StandIn::WindBoardSailed if number == 0 => {
            let (feet, turned) = sailor_on_board(size, heel_rad);
            return Some(Transform {
                translation: (feet - Vec3::new(0.0, ground_drop, 0.0)).as_dvec3(),
                rotation: turned,
                scale: Vec3::ONE,
            });
        }
        // On a scooter or a skateboard the feet are on the deck, and nobody else has room.
        StandIn::Bike if size.x < SCOOTER_BELOW_M && number > 0 => return None,
        // In roller skates, facing the way they go.
        StandIn::Bike if size.x < SKATEBOARD_BELOW_M && size.z < SKATES_BELOW_M => {
            (Vec3::new(0.0, size.y + HIPS_UP_M, 0.0), 0.0)
        }
        // Across a skateboard, the left foot ahead.
        StandIn::Bike if size.x < SKATEBOARD_BELOW_M => {
            (Vec3::new(0.0, size.y + HIPS_UP_M, 0.0), -FRAC_PI_2)
        }
        StandIn::Bike if size.x < SCOOTER_BELOW_M => {
            let hips = SCOOTER_DECK_UP_M + HIPS_UP_M;
            (Vec3::new(0.0, hips, SCOOTER_BACK_M), 0.0)
        }
        StandIn::Bike => {
            let back = *SADDLE_BACK_SHARES.get(number)?;
            let hips = size.y * SADDLE_UP_SHARE;
            (Vec3::new(0.0, hips, back * size.z), 0.0)
        }
        StandIn::Horse if number == 0 => {
            let ahead_m = size.z * HORSE_SEAT_AHEAD_SHARE;
            (Vec3::new(0.0, size.y * HORSE_SEAT_UP_SHARE, -ahead_m), 0.0)
        }
        StandIn::Dinghy if number == 0 => {
            // On the high edge, facing in. A turn about Y is to port.
            let out = (-heel_rad / FULLY_OUT_AT_RAD).clamp(-1.0, 1.0);
            let side = if out < 0.0 { -1.0 } else { 1.0 };
            (
                Vec3::new(side * size.x * 0.42, size.y, HELM_BACK_SHARE * size.z),
                side * FRAC_PI_2,
            )
        }
        _ => return None,
    };
    let feet = hips - Vec3::new(0.0, HIPS_UP_M + ground_drop, 0.0);
    Some(Transform {
        translation: feet.as_dvec3(),
        rotation: Quat::from_rotation_y(turned_rad),
        scale: Vec3::ONE,
    })
}

/// Where whoever works a machine is on it, the feet of one who stands, and whether they sit.
/// At a crane they stand on the ground by its foot.
pub(crate) fn machine_seat(kind: MachineKind, joints: &[f64; JOINTS]) -> (Transform, bool) {
    let (feet, turned, sits) = match kind {
        MachineKind::Forklift => {
            let hips = Vec3::new(0.0, FORKLIFT_SEAT_UP_M, FORKLIFT_SEAT_BACK_M);
            (hips - Vec3::Y * HIPS_UP_M, 0.0, true)
        }
        MachineKind::Digger => {
            // They turn with the cab.
            let turned = -joints[0] as f32;
            let hips = Quat::from_rotation_y(turned) * DIGGER_SEAT_M;
            (hips - Vec3::Y * HIPS_UP_M, turned, true)
        }
        MachineKind::PalletTruck => (Vec3::Z * PALLET_TRUCK_STANDS_BACK_M, 0.0, false),
        MachineKind::QuayCrane => (Vec3::Z * QUAY_CRANE_STANDS_BACK_M, 0.0, false),
        MachineKind::TowerCrane => (Vec3::Z * TOWER_CRANE_STANDS_BACK_M, 0.0, false),
    };
    let at = Transform {
        translation: feet.as_dvec3(),
        rotation: Quat::from_rotation_y(turned),
        scale: Vec3::ONE,
    };
    (at, sits)
}

/// Where someone is who has the place `on` something at `at`.
pub(crate) fn aboard(at: &Transform, on: &Transform) -> Transform {
    let offset = at.rotation.rotate(on.translation.as_vec3());
    Transform {
        translation: at.translation + offset.as_dvec3(),
        rotation: (at.rotation * on.rotation).normalize(),
        scale: Vec3::ONE,
    }
}

/// Whether someone at `person` sits on one of the seats of a figure at `at`.
pub(crate) fn sits_on(
    person: &Transform,
    at: &Transform,
    kind: StandIn,
    size: Vec3,
    ground_drop: f32,
) -> bool {
    let apart = (person.translation - at.translation).as_vec3();
    let here = at.rotation.inverse().rotate(apart);
    // A dinghy has its one seat on either side.
    [-1.0, 1.0].into_iter().any(|heel_rad| {
        (0..)
            .map_while(|number| seat(kind, size, ground_drop, number, heel_rad))
            .any(|seat| seat.translation.as_vec3().distance(here) < ON_IT_M)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::DVec3;

    const DINGHY: Vec3 = Vec3::new(1.6, 0.65, 4.2);

    #[test]
    fn whoever_sails_sits_out_on_the_high_side_and_faces_in() {
        let to_starboard = seat(StandIn::Dinghy, DINGHY, 0.2, 0, 0.2).unwrap();
        let to_port = seat(StandIn::Dinghy, DINGHY, 0.2, 0, -0.2).unwrap();
        assert!(to_starboard.translation.x < -0.5 && to_port.translation.x > 0.5);
        for place in [to_starboard, to_port] {
            let faces = place.rotation.rotate(Vec3::new(0.0, 0.0, -1.0));
            assert!(f64::from(faces.x) * place.translation.x < -0.5, "{place:?}");
        }
        assert!(seat(StandIn::Dinghy, DINGHY, 0.2, 1, 0.0).is_none());
        assert!(seat(StandIn::Car, DINGHY, 0.2, 0, 0.0).is_none());
    }

    #[test]
    fn people_go_with_what_they_sit_on() {
        let size = Vec3::new(2.2, 1.3, 6.0);
        let at = Transform::from_translation(DVec3::new(5.0e6, 2.0, -3.0e6))
            .with_rotation(Quat::from_rotation_y(0.8));
        for number in 0..BOAT_SEATS.len() {
            let on = seat(StandIn::Boat, size, 0.45, number, 0.0).unwrap();
            let sits = aboard(&at, &on);
            assert!(sits_on(&sits, &at, StandIn::Boat, size, 0.45));
        }
        let ashore = Transform::from_translation(at.translation + DVec3::new(0.0, 0.0, 4.0));
        assert!(!sits_on(&ashore, &at, StandIn::Boat, size, 0.45));
        assert!(seat(StandIn::Boat, size, 0.45, BOAT_SEATS.len(), 0.0).is_none());
    }
}
