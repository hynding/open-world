//! What comes off cars, motorcycles, boats and aircraft in a crash, and putting it back.
//!
//! How hard a part is held, when it hangs loose and when it comes off are worked out in
//! `ow_vehicles`. Here the blows are passed on to that, what came off is thrown into the world
//! as a piece like any other, and the vehicle is shown and driven without it.

use super::PlayServer;
use super::craft::{Craft, CraftUnit, rigging};
use crate::ServerContext;
use crate::primitives::part_in_place;
use ow_destruction::Material;
use ow_entity::{Entity, World};
use ow_flight::{HelicopterMake, PlaneMake};
use ow_math::{Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::Shape;
use ow_port_telemetry::Severity;
use ow_session::Appearance;
use ow_vehicles::{Build, Fixings, Held, PartRules, Parts, helicopter_part};

/// How far a part that has come off starts out from where it was, so that it is clear of the
/// vehicle, in metres.
const CLEAR_M: f32 = 0.12;
/// The thinnest a part is to what it lies on, half of that, in metres.
const LEAST_HALF_M: f32 = 0.03;
/// How much smaller than what is drawn of it a part is to what it runs into.
const SOLID_SHARE: f32 = 0.9;
/// How fast a part flies off its vehicle by itself, in metres per second, and how fast it
/// spins, in radians per second for each metre per second it goes.
const SPRINGS_M_S: f32 = 1.2;
const SPIN_RAD_M: f32 = 0.35;
/// The share of the speed a rotor throws itself off with goes up, and how fast that is, in
/// metres per second.
const ROTOR_FLIES_M_S: f32 = 9.0;
/// What the wreck of an aircraft, a boat or a motorcycle costs to mend besides new parts, in
/// dollars.
fn body_dollars(build: Build) -> f64 {
    match build {
        Build::Car => 0.0,
        Build::Motorcycle => 90.0,
        Build::Boat => 220.0,
        Build::Aeroplane | Build::Seaplane => 900.0,
        Build::Helicopter => 1_400.0,
        Build::Jet | Build::HeavyHelicopter => 6_000.0,
    }
}

/// How many times as much of its strength as a car's a crash takes from such a vehicle.
fn frailty(build: Build) -> f64 {
    match build {
        Build::Car | Build::Boat => 1.0,
        Build::Motorcycle => 1.6,
        Build::Helicopter => 2.0,
        Build::Jet | Build::HeavyHelicopter => 1.8,
        Build::Aeroplane | Build::Seaplane => 2.5,
    }
}

/// What such a vehicle of its own arithmetic is put together from, if parts can come off it.
fn build_of(craft: &Craft) -> Option<Build> {
    Some(match craft {
        Craft::Bike(_) | Craft::DirtBike(_) => Build::Motorcycle,
        Craft::Boat(_) => Build::Boat,
        Craft::Plane { make, .. } => match make {
            PlaneMake::Light => Build::Aeroplane,
            PlaneMake::Seaplane => Build::Seaplane,
            PlaneMake::Jet => Build::Jet,
        },
        Craft::Helicopter { make, .. } => match make {
            HelicopterMake::Light => Build::Helicopter,
            HelicopterMake::Heavy => Build::HeavyHelicopter,
        },
        _ => return None,
    })
}

/// How whole one of the vehicles that are not cars is.
#[derive(Debug, Clone, Copy)]
pub(super) struct Wear {
    /// The share of its strength it has left, 0 to 1.
    pub(super) health: f64,
    /// What holds its parts, if any can come off.
    pub(super) fixings: Option<Fixings>,
}

impl Wear {
    /// Of one that has `health` of its strength left and whose parts are like this. `seed`
    /// says how strong its fixings are.
    pub(super) fn new(craft: &Craft, seed: u64, health: f64, parts: Parts) -> Self {
        Self {
            health: health.clamp(0.0, 1.0),
            fixings: build_of(craft).map(|build| Fixings::new(build, seed, parts)),
        }
    }

    /// What it is put together from and how its parts are held.
    pub(super) fn worn(&self) -> Option<(Build, Parts)> {
        self.fixings.map(|it| (it.build(), it.parts()))
    }

    /// How its parts are held.
    pub(super) fn parts(&self) -> Parts {
        self.fixings.map_or(Parts::WHOLE, |it| it.parts())
    }

    /// Takes a crash that would cost a car `share` of its strength, from what lies `towards`
    /// in its own axes, and adds the parts that came off to `off`.
    pub(super) fn crashed(
        &mut self,
        towards: Vec3,
        share: f64,
        rules: &PartRules,
        off: &mut Vec<usize>,
    ) {
        let Some(fixings) = &mut self.fixings else {
            return;
        };
        let share = share * frailty(fixings.build());
        self.health = (self.health - share).max(0.0);
        off.extend(fixings.struck(towards, share, rules));
    }

    /// Tears one part off it, if parts come off at all.
    pub(super) fn torn(&mut self, part: usize, rules: &PartRules, off: &mut Vec<usize>) {
        if let Some(fixings) = &mut self.fixings
            && rules.enabled >= 0.5
            && fixings.tear_off(part)
        {
            off.push(part);
        }
    }
}

/// Parts that have come off a vehicle in this tick.
pub(super) struct Shed {
    /// The vehicle.
    pub(super) entity: Entity,
    /// Which parts, by their numbers.
    pub(super) parts: Vec<usize>,
    /// How fast the vehicle was going, in metres per second in the world.
    pub(super) velocity: Vec3,
}

/// Shows how the parts of a vehicle are held.
pub(super) fn show_parts(world: &mut World, entity: Entity, parts: Parts) {
    let is_new = matches!(
        world.get::<Appearance>(entity),
        Some(Appearance::Figure { dents, .. }) if dents.parts() != parts
    );
    if is_new && let Some(Appearance::Figure { dents, .. }) = world.get_mut::<Appearance>(entity) {
        *dents = dents.with_parts(parts);
    }
}

/// Fixings for whatever a figure shows, if parts can come off that.
pub(super) fn fixings_of(world: &World, entity: Entity, seed: u64) -> Option<Fixings> {
    let Some(Appearance::Figure {
        kind, size, dents, ..
    }) = world.get::<Appearance>(entity)
    else {
        return None;
    };
    let build = kind.build()?;
    // Bicycles are the same figure as motorcycles, and narrower.
    if build == Build::Motorcycle && size.x < crate::bike_mesh::MOTORCYCLE_FROM_M {
        return None;
    }
    Some(Fixings::new(build, seed, dents.parts()))
}

impl PlayServer {
    /// Throws what came off vehicles into the world, where it was on them.
    pub(super) fn throw_parts(&mut self, shed: Vec<Shed>, context: &mut ServerContext<'_>) {
        for one in shed {
            let (
                Some(Appearance::Figure {
                    kind,
                    size,
                    color,
                    ground_drop,
                    dents,
                }),
                Some(on),
            ) = (
                context.world.get::<Appearance>(one.entity).cloned(),
                context.world.get::<Transform>(one.entity).copied(),
            )
            else {
                continue;
            };
            let Some(build) = kind.build() else { continue };
            for part in one.parts {
                let Some(made) = build.parts().get(part) else {
                    continue;
                };
                let dents = dents.of_part(part);
                let (mesh, middle) = part_in_place(build, (size, color, ground_drop), dents);
                let half = mesh
                    .positions
                    .iter()
                    .fold(Vec3::splat(LEAST_HALF_M), |half, at| {
                        half.max(Vec3::from_array(*at).abs())
                    });
                let half = (half * SOLID_SHARE).max(Vec3::splat(LEAST_HALF_M));
                // Out from the middle of the vehicle, by the shares of its size.
                let out = Vec3::new(middle.x / size.x, middle.y / size.y, middle.z / size.z);
                let is_rotor = matches!(build, Build::Helicopter | Build::HeavyHelicopter)
                    && part == helicopter_part::ROTOR;
                let out = if is_rotor {
                    Vec3::Y
                } else {
                    out.normalize_or(Vec3::Y)
                };
                let place = on.translation + on.rotation.rotate(middle + out * CLEAR_M).as_dvec3();
                let springs = if is_rotor {
                    ROTOR_FLIES_M_S
                } else {
                    SPRINGS_M_S
                };
                let push = on.rotation.rotate(out) * springs + one.velocity;
                let up = on.rotation.rotate(Vec3::Y);
                let volume_m3 = 8.0 * half.x * half.y * half.z;
                self.damage.throw_look(
                    context,
                    Transform::from_translation(place).with_rotation(on.rotation),
                    Shape::Cuboid {
                        half_extents_m: half,
                    },
                    Appearance::Figure {
                        kind: ow_session::StandIn::part_of(build),
                        size,
                        color,
                        ground_drop,
                        dents,
                    },
                    (Material::Steel, made.mass_kg as f32 / volume_m3),
                    push,
                    up.cross(push) * SPIN_RAD_M,
                );
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("the {} came off {}", build.part_name(part), called(build)),
                );
            }
        }
    }

    /// What mending a motorcycle, a boat or an aircraft costs now, in cents. Nothing when it
    /// is whole.
    pub(super) fn craft_mending_cents(&self, unit: &CraftUnit) -> Option<i64> {
        let fixings = unit.wear.fixings.as_ref()?;
        if unit.wear.health >= 1.0 && fixings.parts() == Parts::WHOLE && !unit.is_wrecked() {
            return None;
        }
        let body = body_dollars(fixings.build()) * (1.0 - unit.wear.health);
        let dollars = body + fixings.new_parts_dollars(&self.gear.parts);
        Some((dollars * 100.0).round().max(100.0) as i64)
    }

    /// Mends what a player sits on, if they can pay.
    pub(super) fn mend_craft(
        &mut self,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) {
        let price = self
            .crafts
            .get(index)
            // The fire would undo what was paid for.
            .filter(|unit| !self.is_craft_alight(unit))
            .and_then(|unit| self.craft_mending_cents(unit));
        let (Some(price), Some(player), Some(unit)) = (
            price,
            self.players.get_mut(&peer),
            self.crafts.get_mut(index),
        ) else {
            return;
        };
        if player.inventory.pay(price).is_err() {
            return;
        }
        unit.mend();
        unit.repaint(context.world);
        if let Some(body) = unit.solid {
            self.equipment.holes.mend(body);
        }
        self.car_fires.closes_tank(unit.net_id);
        if let Craft::Plane { make, rigging, .. } = &unit.craft {
            let shown = rigging::shown(rigging, *make);
            rigging::show(context.world, unit.entity, shown);
        }
        show_parts(context.world, unit.entity, Parts::WHOLE);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player paid {} to mend what they ride",
                ow_inventory::money_text(price)
            ),
        );
    }
}

/// What a vehicle is called when something came off it.
fn called(build: Build) -> &'static str {
    match build {
        Build::Car => "a car",
        Build::Motorcycle => "a motorcycle",
        Build::Boat => "a boat",
        Build::Aeroplane => "an aeroplane",
        Build::Seaplane => "a seaplane",
        Build::Helicopter => "a helicopter",
        Build::Jet => "a jet",
        Build::HeavyHelicopter => "a heavy helicopter",
    }
}

/// What is off or loose on a vehicle, in words, the missing first. `None` when it is whole.
pub(super) fn in_words(build: Build, parts: Parts) -> Option<String> {
    /// How many are named before the rest are only counted.
    const NAMED: usize = 3;
    let list = |held: Held| {
        let names: Vec<&str> = parts.that_are(held).map(|it| build.part_name(it)).collect();
        let more = names.len().saturating_sub(NAMED);
        let mut words = names
            .iter()
            .take(NAMED)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        if more > 0 {
            words.push_str(&format!(" and {more} more"));
        }
        (!names.is_empty()).then_some(words)
    };
    match (list(Held::Off), list(Held::Loose)) {
        (Some(off), Some(loose)) => Some(format!("Missing: {off}. Loose: {loose}")),
        (Some(off), None) => Some(format!("Missing: {off}")),
        (None, Some(loose)) => Some(format!("Loose: {loose}")),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_vehicles::car_part;

    #[test]
    fn what_is_missing_is_named_before_what_is_loose() {
        let parts = Parts::WHOLE
            .with(car_part::HOOD, Held::Loose)
            .with(car_part::WHEELS, Held::Off);
        let words = in_words(Build::Car, parts);
        assert_eq!(
            words.as_deref(),
            Some("Missing: front left wheel. Loose: hood")
        );
        assert_eq!(in_words(Build::Car, Parts::WHOLE), None);
        let many = (0..6).fold(Parts::WHOLE, |parts, it| parts.with(it, Held::Off));
        let words = in_words(Build::Car, many).unwrap_or_default();
        assert!(words.ends_with("front bumper and 3 more"), "{words}");
    }
}
