//! Gas mains that leak under the road: now and then for no reason anyone knows, in a
//! strong earthquake, or because a script or a tool asks for it. It hisses and smells
//! until the fire brigade has shut it off. A fire beside it lights it, and it may catch
//! fire by itself; then it burns as a flame out of the road and lights trees beside it.
//! When it has leaked for long, what has gathered goes off first.

use super::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::GasRules;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, SeededRng, Transform, Vec3};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};

/// How far off a player one likes best to leak, and at most, in metres.
const LIKES_M: f64 = 30.0;
const WITHIN_M: f64 = 100.0;
/// How far from a player it stays, in metres.
const CLEAR_OF_PLAYERS_M: f64 = 12.0;
/// How far across the crack in the road is, in metres.
const CRACK_M: f32 = 0.9;
/// The colour of the crack, as linear red, green, blue and alpha.
const EARTH: [f32; 4] = [0.05, 0.035, 0.025, 1.0];
/// How often it is looked what lights it and who smells it, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How long word of the smell is shown, and how long it is until it is told again, in
/// seconds.
const TOLD_FOR_S: f64 = 5.0;
const TOLD_EVERY_S: f64 = 25.0;
/// Mixed into the session's number for when one leaks and when one catches fire.
const GAS_SALT: u64 = 0x0067_6173;

/// A request about gas, put in the server's world as a resource by a tool or a check. It
/// is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakGas {
    /// A main is to leak near the first player.
    Leak,
    /// What leaks is to catch fire.
    Light,
}

/// What has come of gas in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GasWatch {
    /// How many mains leak now, and how many of them burn.
    pub leaking: usize,
    /// See [`GasWatch::leaking`].
    pub burning: usize,
    /// How many have been shut off by a crew.
    pub shut_off: u32,
    /// Where the last one is or was.
    pub place: Option<Geodetic>,
}

/// A main that leaks.
struct Leak {
    number: u32,
    entity: Entity,
    place: Geodetic,
    at: Transform,
    is_burning: bool,
    /// How long it has leaked and how long it goes on, in seconds.
    for_s: f64,
    left_s: f64,
}

/// The gas mains of a session.
#[derive(Default)]
pub(super) struct GasMains {
    pub(super) rules: GasRules,
    /// When the next one that is asked for leaks, in seconds of play.
    due_s: Option<f64>,
    /// The last hour of the world that was drawn for.
    hour: Option<i64>,
    /// Whether what leaks was asked to catch fire.
    is_lit: bool,
    leaks: Vec<Leak>,
    numbered: u32,
    /// When each player who smells it is told again, in seconds of play.
    told_again_s: f64,
    watch: GasWatch,
}

impl GasMains {
    pub(super) fn new(rules: GasRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Asks for one to leak at a moment, in seconds of play. Returns false when one is
    /// about to or the rules allow none.
    pub(super) fn ask(&mut self, at_s: f64) -> bool {
        let may = self.rules.enabled >= 0.5 && self.due_s.is_none();
        if may {
            self.due_s = Some(at_s);
        }
        may
    }

    /// Asks for what leaks to catch fire. Returns false when nothing leaks that does not
    /// burn.
    pub(super) fn light(&mut self) -> bool {
        self.is_lit = self.leaks.iter().any(|leak| !leak.is_burning);
        self.is_lit
    }

    /// Where gas comes up, each with its number.
    pub(super) fn leaks(&self) -> impl Iterator<Item = (u32, Geodetic)> {
        self.leaks.iter().map(|leak| (leak.number, leak.place))
    }

    /// Where it burns.
    pub(super) fn flames(&self) -> impl Iterator<Item = Geodetic> + '_ {
        let burning = self.leaks.iter().filter(|leak| leak.is_burning);
        burning.map(|leak| leak.place)
    }

    /// Where gas comes up that the fire brigade knows of, each with its number.
    pub(super) fn reported(&self) -> impl Iterator<Item = (u32, Geodetic)> {
        let after_s = self.rules.reported_after_s;
        self.leaks
            .iter()
            .filter(move |leak| leak.is_burning || leak.for_s >= after_s)
            .map(|leak| (leak.number, leak.place))
    }

    /// Shuts one off, as a crew does.
    pub(super) fn shut_off(&mut self, number: u32) {
        for leak in self.leaks.iter_mut().filter(|leak| leak.number == number) {
            leak.left_s = 0.0;
            self.watch.shut_off += 1;
        }
    }
}

impl PlayServer {
    /// One tick of the gas mains.
    pub(super) fn step_gas(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let now_s = context.clock.simulated_seconds();
        match context.world.remove_resource::<LeakGas>() {
            Some(LeakGas::Leak) => {
                self.gas.ask(now_s);
            }
            Some(LeakGas::Light) => {
                self.gas.light();
            }
            None => {}
        }
        let hour = (self.world_time(now_s).julian_day() * 24.0).floor() as i64;
        let seed = self.config.weather_seed ^ GAS_SALT;
        if self.gas.hour.replace(hour).is_some_and(|last| last != hour)
            && !self.scenario_brings_its_own()
            && SeededRng::new(seed)
                .fork(hour.unsigned_abs())
                .chance((self.gas.rules.a_day / 24.0).clamp(0.0, 1.0))
        {
            self.gas.ask(now_s);
        }
        if self.gas.due_s.is_some_and(|due_s| due_s <= now_s) {
            self.gas.due_s = None;
            self.start_leak(context);
        }
        for leak in &mut self.gas.leaks {
            leak.for_s += dt;
            leak.left_s -= dt;
            if leak.left_s <= 0.0 {
                context.world.despawn(leak.entity);
            }
        }
        self.gas.leaks.retain(|leak| leak.left_s > 0.0);
        let tick = context.clock.tick().0;
        if tick.is_multiple_of(LOOK_EVERY_TICKS) && !self.gas.leaks.is_empty() {
            self.light_leaks(&mut SeededRng::new(seed).fork(tick), dt, context);
            self.smell_gas(now_s);
        }
        self.burn_by_gas(dt);
        self.gas.watch.leaking = self.gas.leaks.len();
        self.gas.watch.burning = self.gas.leaks.iter().filter(|leak| leak.is_burning).count();
        context.world.insert_resource(self.gas.watch);
    }

    /// Has a main begin to leak near a player.
    fn start_leak(&mut self, context: &mut ServerContext<'_>) {
        let players = self.watchers();
        let Some((place, heading_rad)) =
            self.traffic
                .kerb_near(&players, (LIKES_M, WITHIN_M), CLEAR_OF_PLAYERS_M)
        else {
            return;
        };
        let frame = LocalFrame::at(place);
        let turned = frame.orientation() * DQuat::from_rotation_y(-heading_rad);
        let at = Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
        let rules = self.gas.rules;
        let (entity, _) = spawn_replicated(context.world, at, looks(StandIn::GasLeak, &rules));
        self.gas.numbered += 1;
        self.gas.leaks.push(Leak {
            number: self.gas.numbered,
            entity,
            place,
            at,
            is_burning: false,
            for_s: 0.0,
            left_s: rules.runs_s,
        });
        self.gas.told_again_s = 0.0;
        self.gas.watch.place = Some(place);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a gas main leaks at {:.6}, {:.6}",
                place.latitude_deg(),
                place.longitude_deg()
            ),
        );
    }

    /// Has what leaks beside a fire, or by bad luck, catch fire, and what burns light the
    /// trees beside it.
    fn light_leaks(&mut self, rng: &mut SeededRng, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.gas.rules;
        let chance = rules.lights_in(dt * LOOK_EVERY_TICKS as f64);
        let is_asked = std::mem::take(&mut self.gas.is_lit);
        let mut leaks = std::mem::take(&mut self.gas.leaks);
        for leak in leaks.iter_mut().filter(|leak| !leak.is_burning) {
            let by_itself = rng.chance(chance);
            let by_fire = !self
                .burning_beside(leak.place, rules.lights_within_m)
                .is_empty();
            if !(is_asked || by_itself || by_fire) {
                continue;
            }
            leak.is_burning = true;
            context.world.despawn(leak.entity);
            (leak.entity, _) =
                spawn_replicated(context.world, leak.at, looks(StandIn::GasFlame, &rules));
            if let Some(energy_j) = self.blasts.rules.energy_j(leak.for_s) {
                self.set_off(leak.place, energy_j, context);
                self.tell_near(leak.place, "The gas has exploded.", context);
            } else {
                self.tell_near(leak.place, "The gas has caught fire.", context);
            }
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "the gas out of a main has caught fire",
            );
            self.light_nearest_tree(leak.place, rules.spreads_within_m);
        }
        self.gas.leaks = leaks;
    }

    /// Tells whoever is near gas that does not burn that they smell it.
    fn smell_gas(&mut self, now_s: f64) {
        if now_s < self.gas.told_again_s {
            return;
        }
        let within_m = self.gas.rules.smelt_within_m;
        let mut is_told = false;
        for player in self.players.values_mut() {
            let at = player.place.to_ecef();
            let smells = self
                .gas
                .leaks
                .iter()
                .any(|leak| !leak.is_burning && leak.place.to_ecef().distance(at) <= within_m);
            if smells && player.world_known {
                player.said = Some((
                    "You smell gas. Keep fire away from it.".to_owned(),
                    now_s + TOLD_FOR_S,
                ));
                is_told = true;
            }
        }
        if is_told {
            self.gas.told_again_s = now_s + TOLD_EVERY_S;
        }
    }

    /// Hurts whoever stands in a flame.
    fn burn_by_gas(&mut self, dt: f64) {
        let rules = self.gas.rules;
        let least = self.town.strike.health_least.clamp(0.0, 1.0) * self.character_rules.health;
        for player in self.players.values_mut() {
            if player.driving.is_some() || player.riding.is_some() {
                continue;
            }
            let at = player.place.to_ecef();
            let near = self.gas.leaks.iter().any(|leak| {
                leak.is_burning && leak.place.to_ecef().distance(at) < rules.harm_within_m
            });
            if near {
                // It hurts, and takes nobody's last.
                let health = player.character.health;
                player.character.health =
                    (health - rules.harm_per_second * dt).max(least.min(health));
            }
        }
    }
}

/// How a leak is seen: its height is that of the flame.
fn looks(kind: StandIn, rules: &GasRules) -> Appearance {
    Appearance::Figure {
        kind,
        size: Vec3::new(CRACK_M, rules.flame_m.max(0.5) as f32, CRACK_M),
        color: EARTH,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}
