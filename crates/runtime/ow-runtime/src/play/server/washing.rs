//! Dirt on the cars, and the car washes at gas stations that take it off.
//!
//! A car gets dirty on its way, sooner off the road and in the wet, and rain takes some of it off.
//! Whoever stops one under the arch of a car wash pays for it from the driver's seat. Water
//! comes down and the dirt goes, for as long as the car stands there.

use super::{CarUnit, PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_built::{FittingKind, OutdoorKind};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
use ow_vehicles::{DirtRules, is_dirty, paint_strength};

/// A car that goes faster than this does not stand, in metres per second.
const STANDS_BELOW_M_S: f32 = 0.5;
/// How far the middle of a car may be from that of the arch, along the way through it and aside,
/// in metres.
const UNDER_M: (f64, f64) = (2.2, 0.9);
/// How often what is seen of the dirt is looked at, in ticks.
const LOOK_EVERY_TICKS: u64 = 15;
/// How often it is said anew that a car is washed, in seconds.
const SAID_EVERY_S: f64 = 1.0;
/// How high the water comes down from, how wide that is and where it does across the arch, in
/// metres.
const FALLS_FROM_M: f32 = 2.5;
const FALL_WIDE_M: f32 = 0.2;
const FALLS_AT_M: [f64; 3] = [-0.9, 0.0, 0.9];
const WET: [f32; 4] = [0.75, 0.85, 0.9, 1.0];
/// How long what came of it is told, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// A car that is being washed.
#[derive(Debug, Clone)]
pub(super) struct Washing {
    /// How long it still takes, in seconds.
    left_s: f64,
    /// How dirty the car was when it began, 0 to 1.
    was: f64,
    /// The water that comes down on it.
    water: Vec<Entity>,
}

/// How the washing of cars goes, kept as a resource of the server's world for checks and tools
/// to read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WashWatch {
    /// The arches that stand near the players: where the foot of each is and which way it faces,
    /// as a compass direction in radians.
    pub arches: Vec<(Geodetic, f64)>,
    /// How many cars are being washed now.
    pub washing: usize,
    /// How many have been washed clean.
    pub washed: u32,
    /// What has been paid, in cents.
    pub paid_cents: i64,
    /// How dirty the dirtiest car is, 0 to 1.
    pub dirtiest: f64,
}

/// The water of an arch that stands at `foot`.
fn water_at(foot: Geodetic, heading_rad: f64, world: &mut World) -> Vec<Entity> {
    let frame = LocalFrame::at(foot);
    let (sin, cos) = heading_rad.sin_cos();
    let falls = FALLS_AT_M.map(|aside_m| {
        let at = frame.to_world(DVec3::new(cos * aside_m, 0.0, sin * aside_m));
        let look = Appearance::Figure {
            kind: StandIn::FallingWater,
            size: Vec3::new(FALL_WIDE_M, FALLS_FROM_M, FALL_WIDE_M),
            color: WET,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let stands = Transform::from_translation(at).with_rotation(frame.orientation().as_quat());
        spawn_replicated(world, stands, look).0
    });
    falls.to_vec()
}

impl CarUnit {
    /// Takes on the dirt of `moved_m` metres.
    pub(super) fn gets_dirty(&mut self, rules: &DirtRules, wetness: f64, moved_m: f64) {
        self.dirt = (self.dirt + rules.gathers(self.ground, wetness, moved_m)).min(1.0);
    }
}

impl PlayServer {
    /// The car wash a car stands in, if it does: where its foot is and which way it faces.
    fn arch_over(&self, unit: &CarUnit) -> Option<(Geodetic, f64)> {
        if unit.gone || unit.car.speed_m_s.abs() > STANDS_BELOW_M_S {
            return None;
        }
        let arches = self.damage.of_kind_near(
            FittingKind::Outdoor(OutdoorKind::CarWashArch),
            unit.place,
            UNDER_M.0 + UNDER_M.1 + f64::from(FALLS_FROM_M),
        );
        arches
            .map(|arch| (arch.foot, arch.heading_rad))
            .find(|(foot, heading_rad)| {
                let at = LocalFrame::at(*foot).to_local(unit.place.to_ecef());
                let (sin, cos) = heading_rad.sin_cos();
                let along_m = at.x * sin - at.z * cos;
                let aside_m = at.x * cos + at.z * sin;
                along_m.abs() < UNDER_M.0
                    && aside_m.abs() < UNDER_M.1
                    && at.y.abs() < f64::from(FALLS_FROM_M)
            })
    }

    fn wash_cents(&self) -> i64 {
        (self.garage.dirt.wash_price.max(0.0) * 100.0).round() as i64
    }

    /// What to say to somebody who has stopped a car under the arch of a car wash.
    pub(super) fn wash_prompt(&self, player: &Player) -> Option<String> {
        let unit = self.cars.get(player.driving?)?;
        if unit.washing.is_some() {
            return Some("The car is being washed. Stay under the arch".to_owned());
        }
        self.arch_over(unit).filter(|_| is_dirty(unit.dirt))?;
        let price = money_text(self.wash_cents());
        Some(if player.inventory.money_cents < self.wash_cents() {
            format!("A car wash costs {price}, and you have less. Press E to get out")
        } else {
            format!("Press 1 to have the car washed: {price}, E to get out")
        })
    }

    /// Has the car somebody drives be washed, if it stands where that is done. Says whether
    /// there was anything of the kind.
    pub(super) fn wash_from_seat(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let price = self.wash_cents();
        let index = self.players.get(&peer).and_then(|player| player.driving);
        let Some(index) = index else { return false };
        let Some(unit) = self.cars.get(index) else {
            return false;
        };
        let is_washed = unit.washing.is_some();
        let Some((foot, heading_rad)) = self
            .arch_over(unit)
            .filter(|_| is_dirty(unit.dirt) && !is_washed)
        else {
            return is_washed;
        };
        let pays = |player: &mut Player| player.inventory.pay(price).is_ok();
        if !self.players.get_mut(&peer).is_some_and(pays) {
            return true;
        }
        self.garage.washes.paid_cents += price;
        let left_s = self.garage.dirt.wash_s.max(0.1);
        if let Some(unit) = self.cars.get_mut(index) {
            unit.washing = Some(Washing {
                left_s,
                was: unit.dirt,
                water: water_at(foot, heading_rad, context.world),
            });
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player has a car washed");
        true
    }

    /// One tick of the rain on the cars and of those that are being washed.
    pub(super) fn step_washing(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.garage.dirt;
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for index in 0..self.cars.len() {
            let Some(unit) = self.cars.get(index) else {
                continue;
            };
            let Some(mut washing) = unit.washing.clone() else {
                continue;
            };
            let goes_on = self.arch_over(unit).is_some();
            let was_s = washing.left_s;
            washing.left_s -= dt;
            let is_done = washing.left_s <= 0.0;
            let is_said =
                (was_s / SAID_EVERY_S).floor() > (washing.left_s.max(0.0) / SAID_EVERY_S).floor();
            if is_said {
                let at = unit.place.to_ecef();
                self.noise.make(NoiseKind::Washes, at, 0.0);
            }
            let id = unit.net_id;
            let Some(unit) = self.cars.get_mut(index) else {
                continue;
            };
            if goes_on && !is_done {
                // Never more than there was.
                let left = washing.left_s / rules.wash_s.max(0.1);
                unit.dirt = unit.dirt.min(washing.was * left);
                unit.washing = Some(washing);
                continue;
            }
            for entity in washing.water {
                context.world.despawn(entity);
            }
            unit.washing = None;
            let words = if is_done {
                unit.dirt = 0.0;
                self.garage.washes.washed += 1;
                "The car is clean."
            } else {
                "The car left the car wash before it was clean."
            };
            context.ports.telemetry.log(Severity::Info, "play", words);
            for player in self.players.values_mut() {
                let is_along = player.along.is_some_and(|along| along.vehicle == id);
                if player.driving == Some(index) || is_along {
                    player.said = Some((words.to_owned(), until_s));
                }
            }
        }
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            self.show_dirt(dt * LOOK_EVERY_TICKS as f64, context);
        }
    }

    /// Lets it rain on the cars for `dt` seconds, and has everybody see how dirty they are.
    fn show_dirt(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.garage.dirt;
        let skies = self.skies();
        let mut dirtiest = 0.0_f64;
        for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
            let rain_mm_h = skies.at(unit.place.to_ecef()).rain_mm_h;
            unit.dirt = rules.rained_on(unit.dirt, rain_mm_h, dt);
            dirtiest = dirtiest.max(unit.dirt);
            let strength = paint_strength(unit.dirt);
            if let Some(Appearance::Figure { color, .. }) =
                context.world.get_mut::<Appearance>(unit.entity)
                && color[3] != strength
            {
                color[3] = strength;
            }
        }
        let arches = self
            .damage
            .of_kind(FittingKind::Outdoor(OutdoorKind::CarWashArch))
            .map(|arch| (arch.foot, arch.heading_rad))
            .collect();
        self.garage.washes = WashWatch {
            arches,
            washing: (self.cars.iter())
                .filter(|unit| unit.washing.is_some())
                .count(),
            dirtiest,
            ..std::mem::take(&mut self.garage.washes)
        };
        context.world.insert_resource(self.garage.washes.clone());
    }
}
