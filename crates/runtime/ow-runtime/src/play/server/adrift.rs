//! What the water and the wind do with things that are loose: crates and balls, pieces of
//! what broke, and cars that end up in the sea.
//!
//! The physics engine knows nothing of water. Each tick the server looks which loose bodies
//! are in it and pushes them as `ow_nature` says. A car floats at first, its engine dead;
//! water comes in, and after a while it goes down.

use super::{Around, CarUnit, PlayServer};
use crate::ServerContext;
use crate::play::ground::GroundTiles;
use ow_destruction::impact_energy_j;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Vec3};
use ow_nature::{AfloatRules, Loose, Moves, NatureRules, Water};
use ow_ocean::Ocean;
use ow_port_physics::{BodyId, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use ow_vehicles::CarRules;

/// The share of the box round a car that its closed cabin, boot and engine bay fill.
const CAR_CLOSED_SHARE: f64 = 0.5;
/// How dense what a car is made of is on the whole, in kilograms per cubic metre.
const CAR_MADE_OF_KG_M3: f64 = 3_500.0;
/// How much of what the back of a car keeps dry stays dry when its front is full: the
/// engine is heavy and it goes down by the nose.
const BACK_STAYS_DRY: f64 = 0.35;
/// How full of water a car is when its engine stops, 0 to 1.
const STOPS_ENGINE: f64 = 0.08;
/// How full a car is when whoever is in it is told that it goes down.
const TELLS_FROM: f64 = 0.02;
/// The wind moves a thing that lies still if it pushes with more than this share of its
/// weight.
const WIND_LIFTS_SHARE: f64 = 0.25;
/// Slower than this a thing lies still as far as the air is concerned, in metres per second.
const STILL_M_S: f64 = 0.05;
/// How much more of a car has to be under water than before for a splash, 0 to 1.
const SPLASH_SHARE: f64 = 0.12;

/// Something loose that falls into the water faster than this splashes, in metres per second: what
/// is slower only bobs there.
const PLUNGES_FROM_M_S: f64 = 1.3;

/// What is known of the things in the water, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AdriftWatch {
    /// How many loose things are in the water.
    pub things: usize,
    /// How many pieces of what broke are, which a flood may have carried out to sea.
    pub pieces: usize,
    /// The cars in the water: where, how full of water each is and how much of it is under,
    /// both 0 to 1.
    pub cars: Vec<(Geodetic, f64, f64)>,
}

/// How a loose thing of a shape sits in the water. `None` for what has no size of its own.
fn sits(shape: &Shape, mass_kg: f64) -> Option<Loose> {
    let (half, volume_m3) = match shape {
        Shape::Sphere { radius_m } => (
            Vec3::splat(*radius_m),
            4.0 / 3.0 * std::f32::consts::PI * radius_m.powi(3),
        ),
        Shape::Cuboid {
            half_extents_m: half,
        } => (*half, 8.0 * half.x * half.y * half.z),
        Shape::Capsule {
            half_height_m,
            radius_m: r,
        } => (
            Vec3::new(*r, half_height_m + r, *r),
            std::f32::consts::PI * r * r * (2.0 * half_height_m + 4.0 / 3.0 * r),
        ),
        _ => return None,
    };
    Some(Loose {
        half_m: half.as_dvec3(),
        middle_m: DVec3::ZERO,
        mass_kg,
        takes_m3: [f64::from(volume_m3) * 0.5; 2],
    })
}

/// How a body made of one collider sits in the water.
pub(super) fn sits_as(shape: &Shape, body: BodyId, physics: &dyn PhysicsPort) -> Option<Loose> {
    sits(shape, f64::from(physics.body_mass(body).ok()?.mass_kg))
}

/// How a car that is so `full` of water sits in it.
fn car_sits(rules: &CarRules, full: f64) -> Loose {
    let half_m = DVec3::new(rules.width_m, rules.height_m, rules.length_m) * 0.5;
    let closed_m3 = 8.0 * half_m.x * half_m.y * half_m.z * CAR_CLOSED_SHARE;
    let solid_m3 = rules.mass_kg / CAR_MADE_OF_KG_M3;
    let half = |dry: f64| 0.5 * (closed_m3 * dry + solid_m3);
    Loose {
        half_m,
        middle_m: DVec3::ZERO,
        mass_kg: rules.mass_kg,
        takes_m3: [
            half(1.0 - full),
            half(1.0 - full * (1.0 - BACK_STAYS_DRY * (1.0 - full))),
        ],
    }
}

/// What the water and the air are like for all of this tick.
struct Here<'a> {
    nature: NatureRules,
    rules: AfloatRules,
    wind: DVec3,
    ground: &'a GroundTiles,
    ocean: &'a Ocean,
    inflow: &'a super::surge::Inflow,
    character: &'a ow_character::CharacterRules,
    seconds: f64,
    dt: f64,
}

impl Here<'_> {
    /// Pushes a body as the water and the wind do, and says how much of it is under water,
    /// 0 to 1. `blows` is false for what has reckoned with the air itself.
    fn push(&self, body: BodyId, loose: &Loose, blows: bool, physics: &mut dyn PhysicsPort) -> f64 {
        let (Ok(state), Ok(mass)) = (physics.body_state(body), physics.body_mass(body)) else {
            return 0.0;
        };
        let center = mass.center_of_mass;
        if !(center.is_finite()
            && state.linear_velocity.is_finite()
            && state.angular_velocity.is_finite())
        {
            return 0.0;
        }
        let frame = LocalFrame::at_ecef(center);
        let place = Geodetic::from_ecef(center);
        let velocity = frame.direction_to_local(state.linear_velocity.as_dvec3());
        let moves = Moves {
            turn: (frame.orientation().inverse() * state.transform.rotation.as_dquat()).normalize(),
            velocity,
            spin: frame.direction_to_local(state.angular_velocity.as_dvec3()),
        };
        let reach_m = loose.half_m.length();
        let (surface_m, runs) = {
            let around = Around {
                frame,
                ground: self.ground,
                physics: &*physics,
                ocean: self.ocean,
                inflow: self.inflow,
                seconds: self.seconds,
                ignore: None,
                rules: self.character,
                people: &[],
                ladders: &[],
                stems: &[],
                escalators: (&[], 0.0),
                carried_m_s: DVec3::ZERO,
                traffic: &[],
                others: &[],
            };
            let surface_m = ow_character::Surroundings::water_m(&around, 0.0, 0.0)
                .map(|water_m| water_m - place.height_m)
                .filter(|surface_m| *surface_m > -reach_m);
            let runs = if surface_m.is_some() {
                ow_character::Surroundings::current_m_s(&around, 0.0, 0.0)
            } else {
                DVec3::ZERO
            };
            (surface_m, runs)
        };
        let mut under = 0.0;
        if let Some(surface_m) = surface_m {
            let water = Water {
                surface_m,
                runs: runs + self.wind * self.rules.wind_drift,
            };
            let felt = loose.floats(&moves, &water, &self.nature, &self.rules, self.dt);
            under = felt.under;
            for (at, force) in felt.pushes {
                if force != DVec3::ZERO {
                    let _ = physics.apply_force_at_point(
                        body,
                        frame.direction_to_world(force).as_vec3(),
                        center + frame.direction_to_world(at),
                    );
                }
            }
        }
        if blows {
            let density = self.nature.air_at_kg_m3(place.height_m);
            let push = loose.blown(
                &moves,
                self.wind,
                density,
                1.0 - under,
                &self.rules,
                self.dt,
            );
            let weighs_n = loose.mass_kg * self.nature.gravity_m_s2;
            // What lies still is left to sleep unless the wind is up to moving it.
            if velocity.length() > STILL_M_S || push.length() > weighs_n * WIND_LIFTS_SHARE {
                let _ = physics.apply_force(body, frame.direction_to_world(push).as_vec3());
            }
        }
        under
    }
}

impl CarUnit {
    /// Whether water has stopped its engine.
    pub(super) fn is_drowned(&self) -> bool {
        self.full >= STOPS_ENGINE
    }

    /// What whoever is at the wheel is told of a car in the water, if there is anything.
    pub(super) fn water_words(&self) -> Option<&'static str> {
        (self.full > TELLS_FROM).then_some(if self.under > 0.9 {
            "The car is under water. Press E to get out"
        } else if self.under > 0.0 {
            "Water is coming in. Press E to get out"
        } else {
            "The engine is wet: water is running out. Press E to get out"
        })
    }
}

/// Where something loose that has just come to the water went in and how hard, in joules, if it
/// fell fast enough to be heard.
fn plunge(body: BodyId, loose: &Loose, physics: &dyn PhysicsPort) -> Option<(DVec3, f64)> {
    let state = physics.body_state(body).ok()?;
    let at = state.transform.translation;
    let falls_m_s = -state
        .linear_velocity
        .as_dvec3()
        .dot(at.normalize_or(DVec3::Y));
    (falls_m_s > PLUNGES_FROM_M_S).then(|| (at, impact_energy_j(loose.mass_kg, falls_m_s)))
}

impl PlayServer {
    /// One tick of everything loose that the water or the wind has hold of.
    pub(super) fn step_adrift(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        if dt <= 0.0 || self.afloat.enabled < 0.5 || !physics.capabilities().collisions {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let here = Here {
            nature: self.gear.nature,
            rules: self.afloat,
            wind: self.wind_at(1.0),
            ground: &self.ground,
            ocean: &self.config.ocean,
            inflow: &self.surges.inflow,
            character: &self.character_rules,
            seconds,
            dt,
        };
        let mut watch = AdriftWatch::default();
        let mut plunges: Vec<(DVec3, f64)> = Vec::new();
        for prop in &mut self.props {
            if let Some(loose) = &prop.loose {
                let was = std::mem::replace(
                    &mut prop.is_wet,
                    here.push(prop.body, loose, true, physics) > 0.0,
                );
                watch.things += usize::from(prop.is_wet);
                if prop.is_wet && !was {
                    plunges.extend(plunge(prop.body, loose, physics));
                }
            }
        }
        watch.pieces = self.damage.drift(|body, loose, was| {
            let is_wet = here.push(body, loose, true, physics) > 0.0;
            if is_wet && !was {
                plunges.extend(plunge(body, loose, physics));
            }
            is_wet
        });
        for (at, energy_j) in plunges {
            self.noise.make(NoiseKind::Splash, at, energy_j);
        }
        for unit in &mut self.cars {
            if unit.gone {
                continue;
            }
            let loose = car_sits(&unit.car.rules, unit.full);
            let under = here.push(unit.body, &loose, false, physics);
            if under - unit.under > SPLASH_SHARE {
                self.noise
                    .make(NoiseKind::Splash, unit.place.to_ecef(), 0.0);
            }
            // Water that only wets the wheels does not come in.
            let deep = if under > SPLASH_SHARE * 0.5 {
                under
            } else {
                0.0
            };
            let was = unit.full;
            unit.under = under;
            unit.full = here.rules.car_fills(unit.full, deep, unit.health, dt);
            if under > 0.0 {
                watch.cars.push((unit.place, unit.full, under));
            }
            if was < STOPS_ENGINE && unit.full >= STOPS_ENGINE {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    "a car is in the water: its engine has stopped and it is filling up",
                );
            }
        }
        context.world.insert_resource(watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_floats_until_it_is_nearly_full() {
        let rules = CarRules::realistic();
        let water = NatureRules::default().water_density_kg_m3;
        let lifts = |full: f64| {
            let loose = car_sits(&rules, full);
            water * (loose.takes_m3[0] + loose.takes_m3[1]) / loose.mass_kg
        };
        assert!(lifts(0.0) > 2.5, "{}", lifts(0.0));
        assert!(lifts(0.6) > 1.0, "{}", lifts(0.6));
        assert!(lifts(0.95) < 1.0, "{}", lifts(0.95));
        // It goes down by the nose.
        let half = car_sits(&rules, 0.5);
        assert!(half.takes_m3[0] < half.takes_m3[1]);
    }

    #[test]
    fn what_a_thing_is_shaped_like_says_how_much_water_it_moves() {
        let ball = sits(&Shape::Sphere { radius_m: 0.22 }, 4.0).unwrap();
        let moved = ball.takes_m3[0] + ball.takes_m3[1];
        assert!((moved - 0.0446).abs() < 0.001, "{moved}");
        let half_extents_m = Vec3::new(0.5, 0.25, 1.0);
        let slab = sits(&Shape::Cuboid { half_extents_m }, 100.0).unwrap();
        assert!((slab.takes_m3[0] - 0.5).abs() < 1e-6);
    }
}
