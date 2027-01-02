//! The solids of boats and of aircraft that stand: a deck, a wing or a float to climb onto, to
//! stand on and to be carried along by.

use super::craft::{Craft, GearRules, running};
use crate::jet_mesh::{JET_WING_DEEP_M, JET_WING_UP_M};
use crate::plane_mesh::FLOAT_OUT_M;
use crate::seats::{BOAT_SEATS, DECK_UP_SHARE, aircraft_body};
use ow_flight::PlaneMake;
use ow_math::{Quat, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_session::StandIn;
use ow_vehicles::MachineKind;

/// How much lower than its deck a boat runs into things, in metres, so that it does not
/// run into those who stand on it.
const UNDER_DECK_M: f64 = 0.15;
/// How high the top of a float is over its keel, in metres.
const FLOAT_TOP_M: f32 = 0.64;
/// How far over the ground the solid of a machine that rolls begins, in metres.
const MACHINE_CLEAR_M: f32 = 0.12;
/// Slower than this an aircraft stands, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.5;

/// How high the deck of a boat is above the water it lies in, in metres.
fn deck_up_m(gear: &GearRules) -> f32 {
    (gear.boat.height_m - gear.boat.draught_m) as f32
        - gear.boat.height_m as f32 * (1.0 - DECK_UP_SHARE)
}

/// How much of the height of a boat runs into things, from its keel up, in metres.
pub(super) fn bumps_up_to_m(gear: &GearRules) -> f64 {
    gear.boat.height_m * f64::from(DECK_UP_SHARE) - UNDER_DECK_M
}

/// The boxes a craft is made of for whoever comes up against it or stands on it, each by its
/// middle from the origin and its size, in metres. Nothing for what is not solid.
fn solid_parts(craft: &Craft, gear: &GearRules) -> Vec<(Vec3, Vec3)> {
    match craft {
        Craft::Boat(_) => {
            let (wide, long) = (gear.boat.width_m as f32, gear.boat.length_m as f32);
            let (top, tall) = (deck_up_m(gear), gear.boat.height_m as f32 * DECK_UP_SHARE);
            // The hull and its narrower bow, as they are drawn.
            [
                (0.05, Vec3::new(wide, tall, long * 0.8)),
                (-0.42, Vec3::new(wide * 0.6, tall, long * 0.16)),
            ]
            .map(|(back, size)| (Vec3::new(0.0, top - tall * 0.5, back * long), size))
            .to_vec()
        }
        Craft::Plane {
            make: PlaneMake::Jet,
            ..
        } => {
            // The body, and the wing low across it.
            let (wide, long) = (gear.jet.span_m as f32, gear.jet.length_m as f32);
            let size = Vec3::new(wide, gear.jet.height_m as f32, long);
            vec![
                aircraft_body(StandIn::Jet, size, gear.jet.gear_height_m as f32),
                (
                    Vec3::new(0.0, JET_WING_UP_M, 0.3),
                    Vec3::new(wide, 0.2, JET_WING_DEEP_M),
                ),
            ]
        }
        Craft::Plane { make, .. } => {
            let mut parts = plane_parts(gear);
            if make.floats() {
                let floor = -(gear.plane_of(*make).gear_height_m as f32);
                parts.extend([-1.0, 1.0].map(|side| {
                    (
                        Vec3::new(side * FLOAT_OUT_M, floor + FLOAT_TOP_M * 0.5, -0.4),
                        Vec3::new(0.72, FLOAT_TOP_M, 5.6),
                    )
                }));
            }
            parts
        }
        Craft::Helicopter { make, .. } => {
            let rules = gear.helicopter_of(*make);
            let (tall, long) = (rules.height_m as f32, rules.length_m as f32);
            let stands_m = rules.gear_height_m as f32;
            let size = Vec3::new(0.0, tall, long);
            // The cabin and the boom of the tail.
            vec![
                aircraft_body(running(*make, false), size, stands_m),
                (
                    Vec3::new(0.0, tall * 0.57 - stands_m, long * 0.41),
                    Vec3::new(0.2, tall * 0.1, long * 0.58),
                ),
            ]
        }
        Craft::Machine(worked) => {
            let kind = worked.machine.kind;
            if kind == MachineKind::TowerCrane {
                // Its arm alone: the mast is a building of the map.
                let jib_m = worked.machine.joints[3] as f32;
                let middle = Vec3::new(0.0, jib_m + 0.65, -10.0);
                return vec![(middle, Vec3::new(1.1, 1.1, 40.0))];
            }
            let [wide, high, long] = kind.body_m().map(|size| size as f32);
            if kind == MachineKind::QuayCrane {
                // Its foot, and the column on that.
                return vec![
                    (Vec3::Y * 0.15, Vec3::new(wide, 0.3, long)),
                    (Vec3::Y * high * 0.5, Vec3::new(0.45, high, 0.45)),
                ];
            }
            let size = Vec3::new(wide, high - MACHINE_CLEAR_M, long);
            vec![(Vec3::Y * (high + MACHINE_CLEAR_M) * 0.5, size)]
        }
        _ => Vec::new(),
    }
}

/// The same of a small aeroplane without what it stands on: the body with its cabin, the tail
/// behind it, and the wing over both.
pub(super) fn plane_parts(gear: &GearRules) -> Vec<(Vec3, Vec3)> {
    let half_span_m = (gear.plane.span_m * 0.5) as f32;
    vec![
        aircraft_body(StandIn::Plane, Vec3::ONE, 0.0),
        (Vec3::new(0.0, 0.2, 3.1), Vec3::new(0.4, 0.5, 2.0)),
        (
            Vec3::new(0.0, 1.07, -0.62),
            Vec3::new(half_span_m * 2.0, 0.15, 1.5),
        ),
    ]
}

/// Where the solid of a craft is that stands as `at` says: that of a tower crane turns with its
/// arm.
pub(super) fn solid_at(craft: &Craft, at: Transform) -> Transform {
    match craft {
        Craft::Machine(worked) if worked.machine.kind == MachineKind::TowerCrane => Transform {
            rotation: at.rotation * Quat::from_rotation_y(-worked.machine.joints[0] as f32),
            ..at
        },
        _ => at,
    }
}

/// Whether a craft is solid as it is: a boat always, and an aircraft that stands with nobody
/// in it.
pub(super) fn is_solid(craft: &Craft, ridden: bool) -> bool {
    match craft {
        Craft::Boat(_) | Craft::Machine(_) => true,
        Craft::Plane { on_ground, .. } | Craft::Helicopter { on_ground, .. } => {
            *on_ground && !ridden && craft.velocity().length() < STANDS_BELOW_M_S
        }
        _ => false,
    }
}

/// The solid of a craft at `at`, moved by hand. Nothing for what has none, and where nothing
/// is solid.
pub(super) fn craft_body(
    physics: &mut dyn PhysicsPort,
    craft: &Craft,
    at: Transform,
    gear: &GearRules,
) -> Option<BodyId> {
    let parts = solid_parts(craft, gear);
    if parts.is_empty() || !physics.capabilities().collisions {
        return None;
    }
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    for (middle, size) in parts {
        let mut collider = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: size * 0.5,
        });
        collider.offset_m = middle;
        let _ = physics.add_collider(body, collider);
    }
    Some(body)
}

/// Where whoever leaves the helm of a boat stands: on its deck behind their seat, in metres
/// to starboard, up from the water and astern.
pub(super) fn beside_the_helm(gear: &GearRules) -> Vec3 {
    let (_, back) = BOAT_SEATS[0];
    let astern_m = (back + 0.14) * gear.boat.length_m as f32;
    Vec3::new(0.0, deck_up_m(gear), astern_m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_aeroplane_is_solid_only_while_it_stands_empty() {
        let mut plane = Craft::parked_plane(PlaneMake::Seaplane, 1.0, 0.0);
        assert!(is_solid(&plane, false) && !is_solid(&plane, true));
        let gear = GearRules::preset(true);
        // A body, a tail, a wing and two floats.
        assert_eq!(solid_parts(&plane, &gear).len(), 5);
        if let Craft::Plane { on_ground, .. } = &mut plane {
            *on_ground = false;
        }
        assert!(!is_solid(&plane, false));
    }

    #[test]
    fn the_deck_is_above_the_water_and_higher_than_what_runs_into_things() {
        let gear = GearRules::preset(true);
        let deck_m = f64::from(deck_up_m(&gear));
        assert!((0.2..0.8).contains(&deck_m), "{deck_m}");
        assert!(bumps_up_to_m(&gear) - gear.boat.draught_m < deck_m);
        let stands = beside_the_helm(&gear);
        assert!(f64::from(stands.z) < gear.boat.length_m * 0.4);
    }
}
