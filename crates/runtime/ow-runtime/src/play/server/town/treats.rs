//! What people hold in their hand for a while: the ice cream they bought at a truck.

use super::Person;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use ow_entity::{Entity, World};
use ow_math::{SeededRng, Vec3};
use ow_session::{Appearance, CarriedAt, PrimitiveShape, Replicated};

/// How wide and how high an ice cream is with its cone, in metres.
pub(in crate::play::server) const ICE_CREAM_M: Vec3 = Vec3::new(0.085, 0.2, 0.085);
/// Mixed into the number of a person for what they like.
const FLAVOUR_SALT: u64 = 0x636f_6e65;
/// What there is: vanilla, chocolate, strawberry, mint and mango.
const FLAVOURS: [[f32; 4]; 5] = [
    [0.86, 0.8, 0.62, 1.0],
    [0.16, 0.07, 0.03, 1.0],
    [0.82, 0.34, 0.42, 1.0],
    [0.42, 0.75, 0.55, 1.0],
    [0.9, 0.5, 0.08, 1.0],
];

/// The colour of the ice cream that whoever has the number `id` likes.
pub(in crate::play::server) fn ice_cream_color(id: u64) -> [f32; 4] {
    let mut rng = SeededRng::new(id ^ FLAVOUR_SALT);
    let index = rng.index(FLAVOURS.len());
    FLAVOURS.get(index).copied().unwrap_or([1.0; 4])
}

/// Something in somebody's hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Treat {
    pub(super) entity: Entity,
    /// How long it lasts yet, in seconds.
    left_s: f64,
}

impl Person {
    /// Puts an ice cream in their hand that lasts them `lasts_s` seconds.
    pub(super) fn takes_ice_cream(&mut self, lasts_s: f64, world: &mut World) {
        let by = world.get::<Replicated>(self.entity).map(|shown| shown.id);
        let (None, Some(by)) = (self.treat, by) else {
            return;
        };
        let look = Appearance::Carried {
            by,
            at: CarriedAt::Raised,
            shape: PrimitiveShape::IceCream,
            size: ICE_CREAM_M,
            color: ice_cream_color(self.id),
            lights_m: 0.0,
        };
        let at = PlayServer::person_transform(self.place, 0.0);
        let (entity, _) = spawn_replicated(world, at, look);
        self.treat = Some(Treat {
            entity,
            left_s: lasts_s,
        });
    }

    /// Has them eat for `dt` seconds. Whoever is not `calm` drops it.
    pub(super) fn eats(&mut self, dt: f64, calm: bool, world: &mut World) {
        let Some(treat) = &mut self.treat else {
            return;
        };
        treat.left_s -= dt;
        if !calm || treat.left_s <= 0.0 {
            world.despawn(treat.entity);
            self.treat = None;
        }
    }
}
