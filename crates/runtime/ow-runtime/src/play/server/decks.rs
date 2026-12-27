//! The solid of a boat: a deck to climb onto from the water, to stand on and to be
//! carried along by, whoever steers.

use super::craft::{Craft, GearRules};
use crate::seats::{BOAT_SEATS, DECK_UP_SHARE};
use ow_math::{Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};

/// How much lower than its deck a boat runs into things, in metres, so that it does not
/// run into those who stand on it.
const UNDER_DECK_M: f64 = 0.15;

/// How high the deck of a boat is above the water it lies in, in metres.
fn deck_up_m(gear: &GearRules) -> f32 {
    (gear.boat.height_m - gear.boat.draught_m) as f32
        - gear.boat.height_m as f32 * (1.0 - DECK_UP_SHARE)
}

/// How much of the height of a boat runs into things, from its keel up, in metres.
pub(super) fn bumps_up_to_m(gear: &GearRules) -> f64 {
    gear.boat.height_m * f64::from(DECK_UP_SHARE) - UNDER_DECK_M
}

/// The solid of a boat that lies at `at`, moved by hand. Nothing for what has no deck, and
/// where nothing is solid.
pub(super) fn deck_body(
    physics: &mut dyn PhysicsPort,
    craft: &Craft,
    at: Transform,
    gear: &GearRules,
) -> Option<BodyId> {
    if !matches!(craft, Craft::Boat(_)) || !physics.capabilities().collisions {
        return None;
    }
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    let (wide, long) = (gear.boat.width_m as f32, gear.boat.length_m as f32);
    let (top, tall) = (deck_up_m(gear), gear.boat.height_m as f32 * DECK_UP_SHARE);
    // The hull and its narrower bow, as they are drawn.
    let parts = [
        (0.05, Vec3::new(wide, tall, long * 0.8)),
        (-0.42, Vec3::new(wide * 0.6, tall, long * 0.16)),
    ];
    for (back, size) in parts {
        let mut collider = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: size * 0.5,
        });
        collider.offset_m = Vec3::new(0.0, top - tall * 0.5, back * long);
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
    fn the_deck_is_above_the_water_and_higher_than_what_runs_into_things() {
        let gear = GearRules::preset(true);
        let deck_m = f64::from(deck_up_m(&gear));
        assert!((0.2..0.8).contains(&deck_m), "{deck_m}");
        assert!(bumps_up_to_m(&gear) - gear.boat.draught_m < deck_m);
        let stands = beside_the_helm(&gear);
        assert!(f64::from(stands.z) < gear.boat.length_m * 0.4);
    }
}
