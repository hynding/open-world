//! Gas that has gathered goes off when it is lit.
//!
//! The push of the air breaks the windows of shops and the walls next to it, brings down what stands close by,
//! pushes cars and loose things away and knocks people over, each as far out as its
//! pressure says. It leaves a crater in the road, and people run from the noise. As with
//! cars, whoever goes down gets up again.

use super::PlayServer;
use super::damage::{Glass, PaneKey, struck};
use super::parts::Shed;
use super::struck::Oncoming;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::{BlastRules, blast_kpa};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;

/// How far from the middle of whoever is knocked over the push of the air is taken to
/// be the same, in metres: about half a person, and what they walk in a tick.
const PERSON_M: f32 = 0.5;
/// How much upward what is pushed is thrown, as a share of its speed outward.
const UPWARD: f32 = 0.35;
/// How fast what is thrown turns over, in radians per second for each metre per second.
const TUMBLES_RAD_M: f32 = 0.5;
/// How far over the ground the blast is, in metres.
const OVER_GROUND_M: f64 = 0.5;
/// How high the middle of somebody on their feet is, in metres.
const CHEST_M: f64 = 1.1;
/// A prop this heavy goes half as fast as something light, in kilograms.
const HALF_AS_FAST_KG: f32 = 60.0;
/// How many windows of houses and offices one blast breaks at most, since everyone is told of
/// each, and how far off they are looked for, in metres.
const MOST_HOUSE_WINDOWS: usize = 60;
const MOST_WINDOWS_WITHIN_M: u32 = 120;
/// The most windows one blast is seen and heard to break, and how loud one that breaks
/// is, as the energy of an impact in joules.
const MOST_SEEN_WINDOWS: usize = 12;
const WINDOW_J: f64 = 60.0;
/// How high the rim of a crater stands, in metres, and its colour, as linear red,
/// green, blue and alpha: earth and burnt asphalt.
const RIM_M: f32 = 0.16;
const SCORCHED: [f32; 4] = [0.035, 0.03, 0.026, 1.0];
/// Somebody nearer than this keeps a crater from being filled in, in metres.
const NEAR_M: f64 = 60.0;
/// The most craters there are at once; the oldest makes way.
const MOST_CRATERS: usize = 12;
/// How often it is looked which craters are filled in, in ticks.
const LOOK_EVERY_TICKS: u64 = 120;
/// How soon the shaking has died down to about a third, and when it is over, in
/// seconds.
const SHAKES_S: f64 = 0.45;
const SHAKES_FOR_S: f64 = 2.5;

/// What blasts have done in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlastWatch {
    /// How many there have been.
    pub blasts: u32,
    /// How many shop windows they have broken.
    pub windows_broken: u32,
    /// How many posts, fences and trees they have brought down.
    pub felled: u32,
    /// How many cars and loose things they have pushed.
    pub pushed: u32,
    /// Where the craters are now, and how far across each is in metres.
    pub craters: Vec<(Geodetic, f64)>,
}

/// A blast that a tool or a check asks for, put in the server's world as a resource. It is
/// taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GoOff {
    /// Where on the ground it goes off.
    pub place: Geodetic,
    /// Its energy in joules.
    pub energy_j: f64,
}

/// The hole a blast left in the road.
struct Crater {
    at: Geodetic,
    across_m: f64,
    /// When somebody was last near it, in seconds of play.
    minded_s: f64,
    entity: Entity,
}

/// One blast of a moment ago.
struct Recent {
    at_s: f64,
    middle: DVec3,
    energy_j: f64,
}

/// The blasts of a session.
#[derive(Default)]
pub(super) struct Blasts {
    pub(super) rules: BlastRules,
    craters: Vec<Crater>,
    recent: Vec<Recent>,
    /// What knocks people over in the next look at who is knocked over.
    pushes: Vec<Oncoming>,
    watch: BlastWatch,
}

impl Blasts {
    pub(super) fn new(rules: BlastRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Has whoever is there be knocked over when next that is looked at.
    pub(super) fn push(&mut self, one: Oncoming) {
        self.pushes.push(one);
    }

    /// What pushes people over that has not yet.
    pub(super) fn take_pushes(&mut self) -> Vec<Oncoming> {
        std::mem::take(&mut self.pushes)
    }

    /// How fast the ground shakes at a place, in metres per second.
    pub(super) fn shaking_m_s(&self, at: DVec3, now_s: f64) -> f64 {
        self.recent
            .iter()
            .map(|blast| {
                let away_m = blast.middle.distance(at);
                let fades = (-(now_s - blast.at_s).max(0.0) / SHAKES_S).exp();
                self.rules.shaking_m_s(blast.energy_j, away_m) * fades
            })
            .fold(0.0, f64::max)
    }

    /// The middles of the craters, which cars and people go round.
    pub(super) fn craters(&self) -> impl Iterator<Item = Geodetic> {
        self.craters.iter().map(|crater| crater.at)
    }
}

/// Which way something at a place is thrown from the middle of a blast, as a length of
/// about one in the world's axes: outward on the level, and up a little.
pub(super) fn outward(middle: DVec3, at: DVec3) -> Vec3 {
    let up = LocalFrame::at_ecef(middle).up;
    let away = at - middle;
    let level = (away - up * away.dot(up)).normalize_or(DVec3::ZERO);
    level.as_vec3() + up.as_vec3() * UPWARD
}

impl PlayServer {
    /// Sets off so many joules of gas at a place on the ground.
    pub(super) fn set_off(
        &mut self,
        place: Geodetic,
        energy_j: f64,
        context: &mut ServerContext<'_>,
    ) {
        let now_s = context.clock.simulated_seconds();
        let over = Geodetic::new(
            place.latitude_rad,
            place.longitude_rad,
            place.height_m + OVER_GROUND_M,
        );
        let middle = over.to_ecef();
        self.noise.make(NoiseKind::Blast, middle, energy_j);
        self.bells.smells_smoke(middle);
        self.blasts.recent.push(Recent {
            at_s: now_s,
            middle,
            energy_j,
        });
        let before = self.blasts.watch.clone();
        self.blast_things(middle, energy_j, context);
        self.blast_windows(middle, energy_j, context);
        self.blast_rooms(middle, energy_j, context);
        self.blast_walls(middle, energy_j, context);
        self.blast_bridges(middle, energy_j, context);
        self.blast_posts(middle, energy_j, context);
        self.blast_people(over, energy_j, context.ports.physics.as_ref());
        let ran = self
            .town
            .frighten(place, self.blasts.rules.frightens_m.max(0.0));
        self.leave_crater(place, energy_j, now_s, context);
        let watch = &mut self.blasts.watch;
        watch.blasts += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "gas went off with {:.1} MJ: {} windows broke, {} things came down, {} were \
                 pushed away and {ran} people ran",
                energy_j / 1e6,
                watch.windows_broken - before.windows_broken,
                watch.felled - before.felled,
                watch.pushed - before.pushed,
            ),
        );
    }

    /// Pushes the cars and what lies about away.
    fn blast_things(&mut self, middle: DVec3, energy_j: f64, context: &mut ServerContext<'_>) {
        let rules = self.blasts.rules;
        let physics = context.ports.physics.as_mut();
        let least_kpa = rules.knocks_kpa;
        let kpa_at = |at: DVec3| Some(blast_kpa(energy_j, at.distance(middle)));
        let mut pushed = 0;
        let mut going = Vec::new();
        let mut shed: Vec<Shed> = Vec::new();
        for (index, unit) in self.cars.iter_mut().enumerate() {
            let Ok(state) = physics.body_state(unit.body) else {
                continue;
            };
            let at = state.transform.translation;
            let Some(kpa) = kpa_at(at).filter(|kpa| !unit.gone && *kpa >= least_kpa) else {
                continue;
            };
            let (speed_m_s, share) = rules.car_at(kpa);
            let velocity = state.linear_velocity + outward(middle, at) * speed_m_s as f32;
            if physics
                .set_body_velocity(unit.body, velocity, state.angular_velocity)
                .is_ok()
            {
                going.push((index, velocity));
            }
            unit.health = (unit.health - share).max(0.0);
            let from = state.transform.rotation.inverse() * (middle - at).as_vec3();
            struck(&mut unit.blows, from, share);
            let which = super::car_fires::Which::Ours(index, unit.net_id);
            self.car_fires.struck(which, from, share, unit.health);
            let parts = unit.fixings.struck(from, share, &self.gear.parts);
            if !parts.is_empty() {
                shed.push(Shed {
                    entity: unit.entity,
                    parts,
                    velocity,
                });
            }
            pushed += 1;
        }
        let light = self.damage.loose().map(|body| (body, 0.0));
        let props = self.props.iter().map(|prop| (prop.body, prop.mass_kg));
        for (body, mass_kg) in light.chain(props) {
            let Ok(state) = physics.body_state(body) else {
                continue;
            };
            let at = state.transform.translation;
            let Some(kpa) = kpa_at(at).filter(|kpa| *kpa >= least_kpa) else {
                continue;
            };
            let slower = HALF_AS_FAST_KG / (HALF_AS_FAST_KG + mass_kg.max(0.0));
            let speed_m_s = rules.throws_at_m_s(kpa) as f32 * slower;
            let push = outward(middle, at) * speed_m_s;
            let up = LocalFrame::at_ecef(at).up.as_vec3();
            let spin = up.cross(push) * TUMBLES_RAD_M;
            if physics
                .set_body_velocity(
                    body,
                    state.linear_velocity + push,
                    state.angular_velocity + spin,
                )
                .is_ok()
            {
                pushed += 1;
            }
        }
        self.throw_parts(shed, context);
        for (index, velocity) in going {
            self.car_put_down_going(index, velocity);
        }
        self.blasts.watch.pushed += pushed;
    }

    /// Breaks the windows that it reaches, the nearest first.
    fn blast_windows(&mut self, middle: DVec3, energy_j: f64, context: &mut ServerContext<'_>) {
        let least_kpa = self.blasts.rules.windows_kpa;
        let mut reached: Vec<(f64, PaneKey, DVec3)> = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            for window in &worked.windows {
                let away_m = window.middle.distance(middle);
                if blast_kpa(energy_j, away_m) >= least_kpa {
                    let pane = PaneKey {
                        tile: tile.id,
                        building: window.building,
                        glass: Glass::Shop(window.section),
                    };
                    reached.push((away_m, pane, window.middle));
                }
            }
        }
        let reach_m = (1..=MOST_WINDOWS_WITHIN_M)
            .map(f64::from)
            .take_while(|away_m| blast_kpa(energy_j, *away_m) >= least_kpa)
            .last();
        let mut others: Vec<(f64, PaneKey, DVec3)> = self
            .panes_near(middle, reach_m.unwrap_or(0.0))
            .into_iter()
            .map(|(pane, window)| (window.middle.distance(middle), pane, window.middle))
            .filter(|(away_m, ..)| blast_kpa(energy_j, *away_m) >= least_kpa)
            .collect();
        others.sort_by(|a, b| a.0.total_cmp(&b.0));
        others.truncate(MOST_HOUSE_WINDOWS);
        reached.append(&mut others);
        reached.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut broken = 0;
        for (_, pane, at) in reached {
            let is_seen = broken < MOST_SEEN_WINDOWS;
            broken += usize::from(self.break_window(pane, at, WINDOW_J, is_seen, context));
        }
        if broken > 0 {
            self.let_through_broken_windows();
            self.blasts.watch.windows_broken += broken as u32;
        }
    }

    /// Brings down the posts, fences and trees that stand too near.
    fn blast_posts(&mut self, middle: DVec3, energy_j: f64, context: &mut ServerContext<'_>) {
        let rules = self.blasts.rules;
        if rules.fells_kpa <= 0.0 {
            return;
        }
        let push = |at: DVec3| {
            let kpa = blast_kpa(energy_j, at.distance(middle));
            let velocity = outward(middle, at) * rules.throws_at_m_s(kpa) as f32;
            (kpa / rules.fells_kpa, velocity)
        };
        // The lines a pole carried are looked after as all that brings something to a quarter.
        let felled = self.damage.blown_down(&push, context);
        let kpa = |at: DVec3| blast_kpa(energy_j, at.distance(middle));
        self.blow_castles_down(&kpa, context);
        let felled = felled + self.blast_panels(&kpa, &|at| outward(middle, at), context);
        self.blasts.watch.felled += felled + self.blow_down_landmarks(&push, middle, context);
    }

    /// Has whoever stands too near be knocked over when next that is looked at.
    /// A wall between them and the blast takes most of it off them, and so does whatever
    /// somebody who keeps low is behind.
    fn blast_people(&mut self, over: Geodetic, energy_j: f64, physics: &dyn PhysicsPort) {
        let rules = self.blasts.rules;
        let middle = over.to_ecef();
        let mut places: Vec<(Geodetic, bool)> = self
            .town
            .on_their_feet()
            .into_iter()
            .map(|place| (place, false))
            .collect();
        for player in self.players.values() {
            // One in the open is as good as in sight of it.
            let is_behind = player.driving.is_none() && !self.sees(over, player, physics);
            places.push((player.place, is_behind));
        }
        for (place, is_behind) in places {
            let at = place.to_ecef();
            let kpa = blast_kpa(energy_j, at.distance(middle));
            if kpa < rules.knocks_kpa {
                continue;
            }
            let is_behind = is_behind || !self.is_in_line(over, place, CHEST_M, physics);
            let kpa = if is_behind {
                kpa * rules.behind_share.clamp(0.0, 1.0)
            } else {
                kpa
            };
            if kpa < rules.knocks_kpa {
                continue;
            }
            let frame = LocalFrame::at(place);
            let away = frame.direction_to_local(at - middle);
            let level = DVec3::new(away.x, 0.0, away.z).normalize_or(DVec3::X);
            self.blasts.pushes.push(Oncoming {
                by: None,
                name: "a blast",
                in_traffic: false,
                middle: at,
                rotation: frame.orientation().as_quat(),
                velocity: frame
                    .direction_to_world(level * rules.throws_at_m_s(kpa))
                    .as_vec3(),
                half_m: (PERSON_M, PERSON_M),
            });
        }
    }

    /// Leaves a crater where it was.
    fn leave_crater(
        &mut self,
        at: Geodetic,
        energy_j: f64,
        now_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let across_m = self.blasts.rules.crater_across_m(energy_j);
        if across_m <= 0.0 {
            return;
        }
        if self.blasts.craters.len() >= MOST_CRATERS {
            let oldest = self.blasts.craters.remove(0);
            context.world.despawn(oldest.entity);
        }
        let look = Appearance::Figure {
            kind: StandIn::Hole,
            size: Vec3::new(across_m as f32, RIM_M, across_m as f32),
            color: SCORCHED,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        // No two lie the same way round.
        let turned_rad = SeededRng::new(at.longitude_rad.to_bits()).next_f64();
        let lies = self.as_the_ground_lies(at, turned_rad * std::f64::consts::TAU);
        let (entity, _) = spawn_replicated(context.world, lies, look);
        self.blasts.craters.push(Crater {
            at,
            across_m,
            minded_s: now_s,
            entity,
        });
    }

    /// One tick of what blasts leave: the shaking dies down, and craters nobody has been
    /// near for long are filled in.
    pub(super) fn step_blasts(&mut self, context: &mut ServerContext<'_>) {
        if let Some(one) = context.world.remove_resource::<GoOff>() {
            self.set_off(one.place, one.energy_j, context);
        }
        let now_s = context.clock.simulated_seconds();
        self.blasts
            .recent
            .retain(|blast| now_s - blast.at_s < SHAKES_FOR_S);
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            let watchers = self.watchers();
            let lasts_s = self.blasts.rules.crater_lasts_s.max(0.0);
            self.blasts.craters.retain_mut(|crater| {
                let here = crater.at.to_ecef();
                if watchers.iter().any(|at| at.distance(here) < NEAR_M) {
                    crater.minded_s = now_s;
                }
                let stays = now_s - crater.minded_s <= lasts_s;
                if !stays {
                    context.world.despawn(crater.entity);
                }
                stays
            });
        }
        let craters = self.blasts.craters.iter();
        self.blasts.watch.craters = craters.map(|one| (one.at, one.across_m)).collect();
        context.world.insert_resource(self.blasts.watch.clone());
    }
}
