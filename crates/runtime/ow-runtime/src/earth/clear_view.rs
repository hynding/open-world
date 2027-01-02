//! What stands between the camera and the player that no building is: tents, tall vehicles,
//! and the plates of stop signs. The camera comes in front of it, as in front of a wall.

use crate::stall_mesh::stall_solids;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Vec3};
use ow_session::{Appearance, NetId, ReplicatedEntity, StandIn};

/// How far from the player such things are looked for, in metres.
pub(super) const LOOKS_M: f64 = 25.0;
/// Whoever goes faster than this passes signs too quickly for the camera to come in before
/// each, in metres per second.
pub(super) const SIGNS_UP_TO_M_S: f32 = 3.0;
/// The middle of the plate of a stop sign over its foot, and how far from that it hides
/// something, in metres.
const PLATE_M: (f64, f64) = (2.3, 0.5);

/// The box that something keeps the camera out of: its middle and its size in metres, in
/// its own axes from its origin.
fn solid_of(kind: StandIn, size: Vec3, ground_drop: f32) -> Option<(Vec3, Vec3)> {
    match kind {
        // Only the cloth: one sees between its posts.
        StandIn::Stall => {
            let [.., cloth] = stall_solids(size);
            Some((cloth.0 - Vec3::Y * ground_drop, cloth.1))
        }
        StandIn::Bus
        | StandIn::Tram
        | StandIn::Locomotive
        | StandIn::PassengerCar
        | StandIn::CabCar
        | StandIn::FreightLocomotive
        | StandIn::BoxCar
        | StandIn::TankCar
        | StandIn::HopperCar
        | StandIn::ContainerCar
        | StandIn::GarbageTruck
        | StandIn::GarbageTruckReaching
        | StandIn::GarbageTruckTipping
        | StandIn::Sweeper
        | StandIn::MailTruck
        | StandIn::IceCreamTruck
        | StandIn::IceCreamTruckSelling
        | StandIn::FoodTruck
        | StandIn::Ambulance
        | StandIn::AmbulanceHurrying
        | StandIn::AmbulanceThere
        | StandIn::FireEngine
        | StandIn::FireEngineHurrying
        | StandIn::FireEngineThere => Some((Vec3::Y * (size.y * 0.5 - ground_drop), size)),
        _ => None,
    }
}

/// Which share of the way from one place to another a box about a middle is met, if it is
/// and the way does not begin in it.
pub(super) fn enters(from: DVec3, to: DVec3, middle: DVec3, half: DVec3) -> Option<f64> {
    let (start, way) = (from - middle, to - from);
    let (mut enters, mut leaves) = (f64::MIN, f64::MAX);
    for (start, way, half) in [
        (start.x, way.x, half.x),
        (start.y, way.y, half.y),
        (start.z, way.z, half.z),
    ] {
        if way.abs() < 1e-9 {
            if start.abs() > half {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half - start) / way, (half - start) / way);
        enters = enters.max(a.min(b));
        leaves = leaves.min(a.max(b));
    }
    (enters <= leaves && (0.0..=1.0).contains(&enters)).then_some(enters)
}

/// How far from one place towards another the first of the `things` is, in metres, or of the
/// plates of the stop signs whose feet are at `signs`. The player's `own` figure or vehicle
/// is not in the way.
pub(super) fn met_m(
    things: &[ReplicatedEntity],
    signs: &[Geodetic],
    own: NetId,
    from: Geodetic,
    to: Geodetic,
) -> Option<f64> {
    let (start, end) = (from.to_ecef(), to.to_ecef());
    let boxes = things
        .iter()
        .filter(|thing| thing.id != own)
        .filter_map(|thing| {
            let Appearance::Figure {
                kind,
                size,
                ground_drop,
                ..
            } = &thing.appearance
            else {
                return None;
            };
            let (middle, size) = solid_of(*kind, *size, *ground_drop)?;
            let place = thing.transform.translation;
            if place.distance(start) > LOOKS_M {
                return None;
            }
            let back = thing.transform.rotation.inverse();
            let own = |at: DVec3| back.rotate((at - place).as_vec3()).as_dvec3();
            enters(
                own(start),
                own(end),
                middle.as_dvec3(),
                (size * 0.5).as_dvec3(),
            )
        });
    let plates = signs.iter().filter_map(|foot| {
        let frame = LocalFrame::at(*foot);
        let (middle_m, reach_m) = PLATE_M;
        let plate = DVec3::new(0.0, middle_m, 0.0);
        let half = DVec3::new(reach_m, reach_m, reach_m);
        enters(frame.to_local(start), frame.to_local(end), plate, half)
    });
    boxes
        .chain(plates)
        .min_by(f64::total_cmp)
        .map(|share| share * start.distance(end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::Transform;
    use ow_session::Dents;

    fn figure(id: u64, kind: StandIn, size: Vec3, at: DVec3) -> ReplicatedEntity {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 10.0));
        ReplicatedEntity {
            id: NetId(id),
            transform: Transform::from_translation(frame.to_world(at))
                .with_rotation(frame.orientation().as_quat()),
            appearance: Appearance::Figure {
                kind,
                size,
                color: [1.0; 4],
                ground_drop: 0.0,
                dents: Dents::NONE,
            },
            guise: None,
        }
    }

    #[test]
    fn the_camera_keeps_below_a_tent_and_before_a_bus_and_a_sign() {
        let start = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let frame = LocalFrame::at(start);
        let place =
            |x: f64, y: f64, z: f64| Geodetic::from_ecef(frame.to_world(DVec3::new(x, y, z)));
        // The player's head, and the camera over and behind them, to the south.
        let (head, eye) = (place(0.0, 1.6, 0.0), place(0.0, 3.6, 4.5));
        let own = NetId(1);
        let far_m =
            |things: &[ReplicatedEntity], signs: &[Geodetic]| met_m(things, signs, own, head, eye);
        assert_eq!(far_m(&[], &[]), None);
        let tent = figure(
            2,
            StandIn::Stall,
            Vec3::new(3.0, 3.1, 2.6),
            DVec3::new(0.0, 0.0, 1.0),
        );
        let under_m = far_m(std::slice::from_ref(&tent), &[]).unwrap();
        assert!((0.8..2.3).contains(&under_m), "{under_m} m");
        let bus = |id, z| {
            figure(
                id,
                StandIn::Bus,
                Vec3::new(2.5, 3.0, 12.0),
                DVec3::new(0.0, 0.0, z),
            )
        };
        let before_m = far_m(&[bus(2, 9.0), tent], &[]).unwrap();
        assert!((before_m - under_m).abs() < 1e-6);
        assert!(far_m(&[bus(2, 9.0)], &[]).is_some_and(|far_m| far_m > 3.0));
        // Not the bus one rides in, and not one the player's head is in.
        assert_eq!(far_m(&[bus(1, 9.0)], &[]), None);
        assert_eq!(far_m(&[bus(2, 0.0)], &[]), None);
        let foot = place(0.0, 0.0, 2.0);
        assert!(far_m(&[], &[foot]).is_some_and(|far_m| (1.0..2.2).contains(&far_m)));
        assert_eq!(far_m(&[], &[place(3.0, 0.0, 2.0)]), None);
    }
}
