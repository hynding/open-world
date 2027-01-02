//! Cars and loose things that are lifted on a line under a helicopter.
//!
//! What hangs there stays a body in the physics: the line pulls on it, it swings, knocks
//! against walls and comes down where it is let go. The helicopter feels its weight.

use super::craft::Craft;
use super::haul::{End, stretched};
use super::kerb::PlaceKey;
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_destruction::Material;
use ow_entity::Entity;
use ow_flight::SlingRules;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;

/// How far over the foot of a helicopter the hook is, as a share of how high it stands.
const HOOK_UP_SHARE: f64 = 0.4;
/// How much further than the line is long something may be to be hooked up, as a share: the
/// crew let it down that bit further and take it in.
const REACHES_TIMES: f64 = 1.15;
/// How soon the helicopter feels a pull on the line, in seconds.
const FELT_IN_S: f64 = 0.3;
/// The share of its turning that what hangs there keeps from tick to tick.
const TURNS_ON: f32 = 0.97;
/// How thick the line is drawn, in metres, and its colour.
const LINE_THICK_M: f32 = 0.05;
const LINE_COLOR: [f32; 4] = [0.05, 0.05, 0.05, 1.0];
/// How far a line has given when it parts, in metres: that and its pull are what is let loose.
const PARTS_OVER_M: f64 = 0.5;
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 4.0;
/// What a pilot is told who would lift something while somebody hangs on the line.
pub(super) const ON_LINE: &str = "Wait until nobody is on the line.";

/// How far round the hook is looked for something to lift, and how far aside of it a car and
/// something loose are for a pilot who hovers to be told the way there, in metres.
const LOOKS_ROUND_M: f64 = 40.0;
const CARS_WITHIN_M: f64 = 20.0;
const LOOSE_WITHIN_M: f64 = 9.0;
/// For how long a pilot is told that the line has parted, in seconds.
const TOLD_S: f64 = 6.0;
/// A helicopter slower than this hovers, in metres per second.
const HOVERS_BELOW_M_S: f64 = 4.0;

/// How far aside something is, given where it is from the hook.
fn aside_m(from: DVec3) -> f64 {
    from.x.hypot(from.z)
}

/// Where a helicopter that faces `heading_rad` has to go for something that is `from` its hook,
/// in metres east, up and south: over it first, and then down.
fn way_words(from: DVec3, heading_rad: f64, rules: &SlingRules) -> String {
    if aside_m(from) > rules.aside_m {
        let (sin, cos) = heading_rad.sin_cos();
        let ahead_m = from.x * sin - from.z * cos;
        let right_m = from.x * cos + from.z * sin;
        let (by_m, way) = if ahead_m.abs() >= right_m.abs() {
            (ahead_m, if ahead_m > 0.0 { "ahead" } else { "back" })
        } else {
            let side = if right_m > 0.0 {
                "to the right"
            } else {
                "to the left"
            };
            (right_m, side)
        };
        return format!("go {:.0} m {way}", by_m.abs().max(1.0));
    }
    let too_high_m = from.length() - rules.line_m;
    format!("come {:.0} m lower", too_high_m.max(1.0))
}

/// What has been lifted in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SlingWatch {
    /// How many things hang under a helicopter now.
    pub hanging: usize,
    /// How many were hooked up.
    pub hooked: u32,
    /// How many lines have parted.
    pub parted: u32,
    /// Where the last thing that was hooked up is, as long as it hangs.
    pub load: Option<Geodetic>,
}

/// One thing on a line.
struct Slung {
    /// The helicopter it hangs under.
    under: Entity,
    end: End,
    body: BodyId,
    line: Entity,
    /// What the helicopter feels of it, in kilograms.
    felt_kg: f64,
}

/// What hangs under the helicopters of a session.
#[derive(Default)]
pub(super) struct Slings {
    pub(super) rules: SlingRules,
    hanging: Vec<Slung>,
    watch: SlingWatch,
    /// The helicopters whose line has just parted, and for how long their pilots are still
    /// told, in seconds.
    told: Vec<(Entity, f64)>,
}

/// Something that could be hooked up.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Below {
    Loose(BodyId),
    Car(BodyId),
    /// A car at the kerb that has yet to be woken.
    Parked(PlaceKey),
}

impl Slings {
    pub(super) fn new(rules: SlingRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// How much what hangs under a helicopter weighs on it, in kilograms.
    pub(super) fn felt_kg(&self, helicopter: Entity) -> f64 {
        self.under(helicopter).map_or(0.0, |one| one.felt_kg)
    }

    /// The bodies that hang on a line.
    pub(super) fn bodies(&self) -> impl Iterator<Item = BodyId> + '_ {
        self.hanging.iter().map(|one| one.body)
    }

    /// Whether something hangs under a helicopter.
    pub(super) fn carries(&self, helicopter: Entity) -> bool {
        self.under(helicopter).is_some()
    }

    /// Whether something hangs on none of their lines.
    pub(super) fn holds_not(&self, body: BodyId) -> bool {
        self.hanging.iter().all(|one| one.body != body)
    }

    fn under(&self, helicopter: Entity) -> Option<&Slung> {
        self.hanging.iter().find(|one| one.under == helicopter)
    }
}

impl PlayServer {
    /// Where the hook of a helicopter at `place` is, and the heaviest thing it lifts, in
    /// kilograms. Nothing for one that stands or is broken, and for what is none.
    fn hook_under(&self, craft: &Craft, place: Geodetic) -> Option<(DVec3, f64)> {
        let Craft::Helicopter {
            make,
            on_ground: false,
            wrecked: false,
            ..
        } = craft
        else {
            return None;
        };
        let rules = self.gear.helicopter_of(*make);
        let down_m = rules.gear_height_m * (1.0 - HOOK_UP_SHARE);
        let hook = place.to_ecef() - LocalFrame::at(place).up * down_m;
        Some((hook, rules.lifts_kg))
    }

    /// What there is to lift round a hook: what it is, how heavy it is, in kilograms, and where
    /// it is from the hook, in metres east, up and south.
    fn round_the_hook(&self, physics: &dyn PhysicsPort, hook: DVec3) -> Vec<(Below, f64, DVec3)> {
        let frame = LocalFrame::at(Geodetic::from_ecef(hook));
        // What another helicopter lifts is not there to be had.
        let hangs: Vec<BodyId> = self.slings.bodies().collect();
        let loose = self.props.iter().filter(|prop| !hangs.contains(&prop.body));
        let loose = loose.filter_map(|prop| {
            let at = physics.body_state(prop.body).ok()?.transform.translation;
            Some((Below::Loose(prop.body), f64::from(prop.mass_kg), at))
        });
        let cars = self.cars.iter().filter(|unit| !unit.gone);
        let cars = cars
            .filter(|unit| unit.driver.is_none() && !hangs.contains(&unit.body))
            .map(|unit| {
                let at = unit.place.to_ecef();
                (Below::Car(unit.body), unit.made.mass_kg, at)
            });
        let parked = self
            .kerb
            .all()
            .map(|(key, at)| (Below::Parked(key), self.car_rules.mass_kg, at));
        loose
            .chain(cars)
            .chain(parked)
            .filter(|(.., at)| at.distance(hook) < LOOKS_ROUND_M)
            .map(|(below, mass_kg, at)| (below, mass_kg, frame.to_local(at)))
            .filter(|(.., from)| from.y < 0.0)
            .collect()
    }

    /// What lies nearest under a hook, within reach of the line.
    fn below(&self, physics: &dyn PhysicsPort, hook: DVec3) -> Option<Below> {
        let rules = &self.slings.rules;
        self.round_the_hook(physics, hook)
            .into_iter()
            .filter(|(.., from)| {
                from.length() <= rules.line_m * REACHES_TIMES && aside_m(*from) <= rules.aside_m
            })
            .min_by(|a, b| aside_m(a.2).total_cmp(&aside_m(b.2)))
            .map(|(below, ..)| below)
    }

    /// How the pilot of a helicopter that hovers near something it can lift gets its hook over
    /// that: nobody sees from behind what is right below. `heading_rad` is the way it faces.
    fn towards_a_load(
        &self,
        physics: &dyn PhysicsPort,
        (hook, lifts_kg): (DVec3, f64),
        heading_rad: f64,
    ) -> Option<String> {
        let rules = &self.slings.rules;
        let (below, _, from) = self
            .round_the_hook(physics, hook)
            .into_iter()
            .filter(|(below, mass_kg, from)| {
                let within_m = match below {
                    Below::Loose(_) => LOOSE_WITHIN_M,
                    Below::Car(_) | Below::Parked(_) => CARS_WITHIN_M,
                };
                *mass_kg <= lifts_kg && aside_m(*from) <= within_m
            })
            .min_by(|a, b| {
                // A car first: nobody hovers over a street for what lies about in it.
                let order = |it: &(Below, f64, DVec3)| matches!(it.0, Below::Loose(_));
                (order(a).cmp(&order(b))).then(aside_m(a.2).total_cmp(&aside_m(b.2)))
            })?;
        let what = match below {
            Below::Loose(_) => "To lift what lies there",
            Below::Car(_) | Below::Parked(_) => "To lift the car",
        };
        Some(format!("{what} {}", way_words(from, heading_rad, rules)))
    }

    /// What the pilot of a flying helicopter can do with its line, if anything.
    pub(super) fn sling_prompt(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
    ) -> Option<String> {
        let unit = self.ridden(player)?;
        if self.slings.under(unit.entity).is_some() {
            return Some("Press G to let go of what hangs on the line".to_owned());
        }
        if self.slings.told.iter().any(|(one, _)| *one == unit.entity) {
            return Some("The line has parted: fly more gently with a load".to_owned());
        }
        // On the ground the pilot is told how to get out, not of cars beside them.
        if matches!(
            unit.craft,
            Craft::Helicopter {
                on_ground: true,
                ..
            }
        ) {
            return None;
        }
        let (hook, lifts_kg) = self.hook_under(&unit.craft, unit.place)?;
        if self.slings.rules.enabled < 0.5
            || self.buckets.hangs_under(unit.entity)
            || self.has_somebody_on_line(unit.net_id)
        {
            return None;
        }
        let here = self.below(physics, hook).map(|below| match below {
            Below::Loose(_) => "Press G to lift what is below on a line".to_owned(),
            Below::Car(_) | Below::Parked(_) => {
                "Press G to lift the car below on a line".to_owned()
            }
        });
        here.or_else(|| {
            let Craft::Helicopter { machine, .. } = &unit.craft else {
                return None;
            };
            let hovers = machine.flyer.velocity.length() < HOVERS_BELOW_M_S;
            let heading_rad = machine.flyer.heading_rad;
            hovers
                .then(|| self.towards_a_load(physics, (hook, lifts_kg), heading_rad))
                .flatten()
        })
    }

    /// Hooks up what is under the helicopter that a player flies, or lets go of what hangs
    /// there. Returns false when they fly none.
    pub(super) fn sling_pressed(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(unit) = self.crafts.iter().find(|unit| unit.rider == Some(peer)) else {
            return false;
        };
        let (helicopter, craft, place) = (unit.entity, unit.craft, unit.place);
        if !matches!(craft, Craft::Helicopter { .. }) {
            return false;
        }
        let hangs = |one: &Slung| one.under == helicopter;
        if let Some(index) = self.slings.hanging.iter().position(hangs) {
            let slung = self.slings.hanging.remove(index);
            context.world.despawn(slung.line);
            // The hook springs open up at the helicopter, and that is where its crew hear it.
            self.noise.make(NoiseKind::Clank, place.to_ecef(), 0.0);
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "a helicopter lets its load go");
            return true;
        }
        if self.slings.rules.enabled < 0.5 {
            return false;
        }
        let is_climbed = self.has_somebody_on_line(unit.net_id);
        let words = match self.hook_under(&craft, place) {
            Some(_) if is_climbed => ON_LINE.to_owned(),
            None => "Take off first, and hover over what you want to lift.".to_owned(),
            Some(_) if self.buckets.hangs_under(helicopter) => {
                "Wind the water bucket in first.".to_owned()
            }
            Some((hook, lifts_kg)) => self.hook_up(peer, (helicopter, hook, lifts_kg), context),
        };
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer)
            && !words.is_empty()
        {
            player.said = Some((words, until_s));
        }
        true
    }

    /// Hooks up what is below, and says what there is to say about it.
    fn hook_up(
        &mut self,
        peer: PeerId,
        (helicopter, hook, lifts_kg): (Entity, DVec3, f64),
        context: &mut ServerContext<'_>,
    ) -> String {
        const TOO_HEAVY: &str = "That is too heavy for this helicopter.";
        let Some(below) = self.below(context.ports.physics.as_ref(), hook) else {
            return "Nothing to lift here. Hover low over a car or something loose.".to_owned();
        };
        let mut law = "";
        let body = match below {
            Below::Loose(body) | Below::Car(body) => body,
            Below::Parked(_) if self.car_rules.mass_kg > lifts_kg => return TOO_HEAVY.to_owned(),
            Below::Parked(key) => {
                let index = self.wake(key, context);
                let Some(unit) = index.and_then(|index| self.cars.get(index)) else {
                    return String::new();
                };
                let body = unit.body;
                // Whoever lifts someone's car means to take it.
                law = self.offend_if_seen(peer, ow_agents::Offence::TakeCar, context);
                body
            }
        };
        // By its roof, for it to hang upright.
        let (mass_kg, up_m) = self
            .cars
            .iter()
            .find(|unit| !unit.gone && unit.body == body)
            .map(|unit| (unit.made.mass_kg, unit.made.height_m as f32 * 0.5))
            .or_else(|| {
                let prop = self.props.iter().find(|prop| prop.body == body)?;
                Some((f64::from(prop.mass_kg), 0.0))
            })
            .unwrap_or((f64::INFINITY, 0.0));
        if mass_kg > lifts_kg {
            return TOO_HEAVY.to_owned();
        }
        let end = End::on(body, Vec3::new(0.0, up_m, 0.0), mass_kg);
        let Some((at, _)) = end.state(context.ports.physics.as_ref()) else {
            return String::new();
        };
        let (line, _) = spawn_replicated(
            context.world,
            stretched(hook, at),
            Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: Vec3::new(LINE_THICK_M, LINE_THICK_M, 1.0),
                color: LINE_COLOR,
            },
        );
        self.slings.hanging.push(Slung {
            under: helicopter,
            end,
            body,
            line,
            felt_kg: 0.0,
        });
        self.slings.watch.hooked += 1;
        self.noise.make(NoiseKind::Clank, at, 0.0);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a helicopter hooks up something of {mass_kg:.0} kg"),
        );
        format!("Hooked up. Climb slowly.{law}")
    }

    /// One tick of what hangs under helicopters.
    pub(super) fn step_slings(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if dt <= 0.0 {
            return;
        }
        let rules = self.slings.rules;
        let gravity_m_s2 = self.nature().gravity_m_s2.max(0.1);
        let mut hanging = std::mem::take(&mut self.slings.hanging);
        let mut parted = 0;
        for (_, left_s) in &mut self.slings.told {
            *left_s -= dt;
        }
        self.slings.told.retain(|(_, left_s)| *left_s > 0.0);
        let mut load = None;
        hanging.retain_mut(|one| {
            let unit = self
                .crafts
                .iter()
                .find(|unit| unit.entity == one.under && unit.rider.is_some());
            let hook = unit.and_then(|unit| {
                let (hook, _) = self.hook_under(&unit.craft, unit.place)?;
                let goes = LocalFrame::at(unit.place).direction_to_world(unit.craft.velocity());
                Some((hook, goes))
            });
            let physics = context.ports.physics.as_mut();
            let held = hook.zip(one.end.state(physics));
            let Some(((hook, hook_goes), (at, goes))) = held else {
                context.world.despawn(one.line);
                return false;
            };
            let way = hook - at;
            let along = way.normalize_or(DVec3::Y);
            let parts = hook_goes - goes;
            let pull_n = rules.pull_n(way.length(), parts.dot(along), one.end.mass_kg);
            if pull_n > rules.breaks_n {
                parted += 1;
                let energy_j = pull_n * PARTS_OVER_M;
                let snaps = NoiseKind::Broke(Material::Rope);
                self.noise.make(snaps, hook, energy_j);
                self.slings.told.push((one.under, TOLD_S));
                context.world.despawn(one.line);
                return false;
            }
            if pull_n > 0.0 {
                let aside = parts - along * parts.dot(along);
                let steadies = aside * (one.end.mass_kg * rules.steadies_a_second);
                one.end.pull((along * pull_n).as_vec3(), at, physics);
                one.end.pull(steadies.as_vec3(), at, physics);
                if let Ok(state) = physics.body_state(one.body) {
                    let _ = physics.set_body_velocity(
                        one.body,
                        state.linear_velocity,
                        state.angular_velocity * TURNS_ON,
                    );
                }
            }
            let up = LocalFrame::at(Geodetic::from_ecef(hook)).up;
            let weighs_kg = pull_n * along.dot(up).max(0.0) / gravity_m_s2;
            one.felt_kg += (weighs_kg - one.felt_kg) * (dt / FELT_IN_S).min(1.0);
            if let Some(transform) = context.world.get_mut::<Transform>(one.line) {
                *transform = stretched(hook, at);
            }
            load = Some(Geodetic::from_ecef(at));
            true
        });
        self.slings.watch.parted += parted;
        self.slings.watch.hanging = hanging.len();
        self.slings.watch.load = load;
        self.slings.hanging = hanging;
        context.world.insert_resource(self.slings.watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn a_pilot_is_told_the_way_over_a_load_and_then_down_to_it() {
        let rules = SlingRules::default();
        let words = |from: (f64, f64, f64), heading_rad: f64| {
            way_words(DVec3::new(from.0, from.1, from.2), heading_rad, &rules)
        };
        // North is ahead of whoever faces it, and on the left of whoever faces east.
        assert_eq!(words((0.0, -5.0, -12.0), 0.0), "go 12 m ahead");
        assert_eq!(words((0.0, -5.0, -12.0), FRAC_PI_2), "go 12 m to the left");
        assert_eq!(words((7.0, -5.0, 2.0), 0.0), "go 7 m to the right");
        assert_eq!(words((1.0, -5.0, 9.0), 0.0), "go 9 m back");
        let high_m = rules.line_m + 8.0;
        assert_eq!(words((0.0, -high_m, 0.0), 0.0), "come 8 m lower");
    }
}
