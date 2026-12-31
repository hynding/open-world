//! What people hold in their hand for a while: the ice cream they bought at a truck, and what
//! they carry out of a shop.

use super::Person;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use ow_entity::{Entity, World};
use ow_math::{SeededRng, Vec3};
use ow_props::Prop;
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

/// What people carry out of a shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bought {
    /// Something hot to drink.
    Cup,
    /// A paper bag.
    Bag,
}

/// The width, height and depth of a cup and of a bag, in metres.
const CUP_M: Vec3 = Vec3::new(0.09, 0.14, 0.09);
const BAG_M: Vec3 = Vec3::new(0.13, 0.46, 0.28);
const CUP_COLOR: [f32; 4] = [0.45, 0.28, 0.14, 1.0];
/// What colours bags are: brown paper, white, blue and green.
const BAG_COLORS: [[f32; 4]; 4] = [
    [0.52, 0.36, 0.2, 1.0],
    [0.85, 0.85, 0.83, 1.0],
    [0.1, 0.25, 0.5, 1.0],
    [0.12, 0.38, 0.22, 1.0],
];

/// The size of a box people move house with, in metres, its colour, and the longest somebody
/// carries one, in seconds.
pub(super) const BOX_M: Vec3 = Vec3::new(0.5, 0.36, 0.4);
pub(super) const BOX_COLOR: [f32; 4] = [0.45, 0.31, 0.17, 1.0];
const BOX_LASTS_S: f64 = 600.0;

/// Something in somebody's hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Treat {
    pub(super) entity: Entity,
    /// How long it lasts yet, in seconds.
    left_s: f64,
    /// Whether it is from a shop.
    is_bought: bool,
}

impl Person {
    /// Puts an ice cream in their hand that lasts them `lasts_s` seconds.
    pub(super) fn takes_ice_cream(&mut self, lasts_s: f64, world: &mut World) {
        let look = (
            CarriedAt::Raised,
            PrimitiveShape::IceCream,
            ICE_CREAM_M,
            ice_cream_color(self.id),
        );
        self.holds(look, lasts_s, false, world);
    }

    /// Puts what they bought in their hand for `lasts_s` seconds.
    pub(super) fn takes(&mut self, bought: Bought, lasts_s: f64, world: &mut World) {
        let color = (self.id >> 16) as usize % BAG_COLORS.len();
        let color = BAG_COLORS.get(color).copied().unwrap_or([1.0; 4]);
        let look = match bought {
            Bought::Cup => (
                CarriedAt::Raised,
                PrimitiveShape::Prop(Prop::Cup),
                CUP_M,
                CUP_COLOR,
            ),
            Bought::Bag => (
                CarriedAt::Hand,
                PrimitiveShape::Prop(Prop::ShoppingBag),
                BAG_M,
                color,
            ),
        };
        self.holds(look, lasts_s, true, world);
    }

    /// Whether they hold something from a shop.
    pub(super) fn has_bought(&self) -> bool {
        self.treat.is_some_and(|treat| treat.is_bought)
    }

    /// Has them carry a box for as long as it takes.
    pub(super) fn takes_box(&mut self, world: &mut World) {
        let look = (
            CarriedAt::Hand,
            PrimitiveShape::Prop(Prop::Carton),
            BOX_M,
            BOX_COLOR,
        );
        self.holds(look, BOX_LASTS_S, false, world);
    }

    /// Has them put down what they hold.
    pub(super) fn puts_down(&mut self, world: &mut World) {
        if let Some(treat) = self.treat.take() {
            world.despawn(treat.entity);
        }
    }

    fn holds(
        &mut self,
        (at, shape, size, color): (CarriedAt, PrimitiveShape, Vec3, [f32; 4]),
        lasts_s: f64,
        is_bought: bool,
        world: &mut World,
    ) {
        let by = world.get::<Replicated>(self.entity).map(|shown| shown.id);
        let (None, Some(by)) = (self.treat, by) else {
            return;
        };
        let look = Appearance::Carried {
            by,
            at,
            shape,
            size,
            color,
            lights_m: 0.0,
        };
        let at = PlayServer::person_transform(self.place, 0.0);
        let (entity, _) = spawn_replicated(world, at, look);
        self.treat = Some(Treat {
            entity,
            left_s: lasts_s,
            is_bought,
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
