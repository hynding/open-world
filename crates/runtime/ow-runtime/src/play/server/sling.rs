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

    /// What lies nearest under a hook, within reach of the line.
    fn below(&self, physics: &dyn PhysicsPort, hook: DVec3) -> Option<Below> {
        let rules = &self.slings.rules;
        // What another helicopter lifts is not there to be had.
        let hangs: Vec<BodyId> = self.slings.bodies().collect();
        let frame = LocalFrame::at(Geodetic::from_ecef(hook));
        let aside_m = |at: DVec3| {
            let from = frame.to_local(at);
            let aside_m = from.x.hypot(from.z);
            let is_near = from.y < 0.0
                && from.length() <= rules.line_m * REACHES_TIMES
                && aside_m <= rules.aside_m;
            is_near.then_some(aside_m)
        };
        let loose = self.props.iter().filter(|prop| !hangs.contains(&prop.body));
        let loose = loose.filter_map(|prop| {
            let at = physics.body_state(prop.body).ok()?.transform.translation;
            Some((Below::Loose(prop.body), aside_m(at)?))
        });
        let cars = self.cars.iter().filter(|unit| !unit.gone);
        let cars = cars
            .filter(|unit| unit.driver.is_none() && !hangs.contains(&unit.body))
            .filter_map(|unit| {
                let at = unit.place.to_ecef();
                Some((Below::Car(unit.body), aside_m(at)?))
            });
        let parked = self
            .kerb
            .all()
            .filter_map(|(key, at)| Some((Below::Parked(key), aside_m(at)?)));
        loose
            .chain(cars)
            .chain(parked)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(below, _)| below)
    }

    /// What the pilot of a flying helicopter can do with its line, if anything.
    pub(super) fn sling_prompt(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
    ) -> Option<&'static str> {
        let unit = self.ridden(player)?;
        if self.slings.under(unit.entity).is_some() {
            return Some("Press G to let go of what hangs on the line");
        }
        let (hook, _) = self.hook_under(&unit.craft, unit.place)?;
        if self.slings.rules.enabled < 0.5
            || self.buckets.hangs_under(unit.entity)
            || self.has_somebody_on_line(unit.net_id)
        {
            return None;
        }
        self.below(physics, hook).map(|below| match below {
            Below::Loose(_) => "Press G to lift what is below on a line",
            Below::Car(_) | Below::Parked(_) => "Press G to lift the car below on a line",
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
