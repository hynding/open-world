//! Fire hydrants that a car has knocked off: the water comes out of the pipe, throws
//! whoever walks into it, lifts what is light, puts out trees beside it, and stops when
//! somebody has turned it off.

use super::PlayServer;
use super::damage::Damage;
use super::ragdoll::Fall;
use super::struck::STRUCK_LOW;
use crate::{ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_destruction::{HydrantRules, ObjectKind};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};

/// The stub of the pipe that is left, across and up, in metres.
const STUB_M: f32 = 0.32;
/// The colour of the pipe, as linear red, green, blue and alpha.
pub(super) const IRON: [f32; 4] = [0.12, 0.11, 0.1, 1.0];
/// How fast the water sends someone up and aside, in metres per second.
const THROWS_M_S: (f32, f32) = (6.5, 3.0);
/// How often it is looked which trees burn beside one, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// What broken hydrants have done in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HydrantWatch {
    /// How many run now.
    pub running: usize,
    /// How many have been knocked off.
    pub broken: u32,
    /// How many times one took a player off their feet.
    pub thrown: u32,
    /// How many trees they put out.
    pub put_out: u32,
}

/// How high water has to go to throw somebody off their feet, in metres.
const THROWS_FROM_M: f64 = 1.0;

/// Water that comes up out of a pipe.
pub(super) struct Jet {
    /// What is seen of it.
    entities: Vec<Entity>,
    place: Geodetic,
    /// How high it goes, in metres.
    high_m: f64,
    /// Whether drivers have to go round it.
    is_in_road: bool,
    left_s: f64,
    /// The burning trees beside it, and how long it has wetted them, in seconds.
    trees: Vec<(TileId, u32)>,
    wetted_s: f64,
}

impl Jet {
    /// Water at a place that goes `high_m` metres up for `runs_s` seconds, seen as some
    /// entities, which go when it stops.
    pub(super) fn new(entities: Vec<Entity>, place: Geodetic, high_m: f64, runs_s: f64) -> Self {
        Self {
            entities,
            place,
            high_m,
            is_in_road: false,
            left_s: runs_s,
            trees: Vec::new(),
            wetted_s: 0.0,
        }
    }

    /// The same water, in the way of drivers.
    pub(super) fn in_the_road(self) -> Self {
        Self {
            is_in_road: true,
            ..self
        }
    }
}

/// The broken hydrants of a session, and what else water shoots out of.
#[derive(Default)]
pub(super) struct Hydrants {
    pub(super) rules: HydrantRules,
    jets: Vec<Jet>,
    watch: HydrantWatch,
}

impl Hydrants {
    pub(super) fn new(rules: HydrantRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Has water come up.
    pub(super) fn run(&mut self, jet: Jet) {
        self.jets.push(jet);
    }

    /// Has the water stop that comes up at a place.
    pub(super) fn stop_at(&mut self, place: Geodetic) {
        for jet in self.jets.iter_mut().filter(|jet| jet.place == place) {
            jet.left_s = 0.0;
        }
    }

    /// Where it comes up.
    pub(super) fn places(&self) -> impl Iterator<Item = Geodetic> {
        self.jets.iter().map(|jet| jet.place)
    }

    /// Where it comes up in the way of drivers.
    pub(super) fn in_roads(&self) -> impl Iterator<Item = Geodetic> {
        self.jets
            .iter()
            .filter(|jet| jet.is_in_road)
            .map(|jet| jet.place)
    }
}

impl PlayServer {
    /// One tick of the broken hydrants.
    pub(super) fn step_hydrants(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.hydrants.rules;
        for place in std::mem::take(&mut self.damage.hydrants_off) {
            self.hydrants.watch.broken += 1;
            // None comes out where the quarter has no water.
            if rules.enabled < 0.5 || !self.has_water_at(place) {
                continue;
            }
            let frame = LocalFrame::at(place);
            let (entity, _) = spawn_replicated(
                context.world,
                Transform::from_translation(frame.origin)
                    .with_rotation(frame.orientation().as_quat()),
                Appearance::Figure {
                    kind: StandIn::BrokenHydrant,
                    // Its height is that of the water.
                    size: Vec3::new(STUB_M, rules.jet_m.max(0.5) as f32, STUB_M),
                    color: IRON,
                    ground_drop: 0.0,
                    dents: ow_session::Dents::NONE,
                },
            );
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "water shoots out of a broken hydrant",
            );
            self.hydrants
                .run(Jet::new(vec![entity], place, rules.jet_m, rules.runs_s));
        }
        let looks = context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS);
        let mut jets = std::mem::take(&mut self.hydrants.jets);
        jets.retain_mut(|jet| {
            jet.left_s -= dt;
            if jet.left_s <= 0.0 {
                for entity in jet.entities.drain(..) {
                    context.world.despawn(entity);
                }
                return false;
            }
            if looks {
                jet.trees = self.burning_beside(jet.place, rules.douses_within_m);
            }
            if jet.trees.is_empty() {
                jet.wetted_s = 0.0;
            } else {
                jet.wetted_s += dt;
                if jet.wetted_s >= rules.douses_s {
                    for (tile, index) in jet.trees.drain(..) {
                        let key = Damage::tree_key(index);
                        let mut condition = self.damage.book.condition(tile, key);
                        condition.burning = false;
                        self.damage.book.set(tile, key, condition);
                        self.hydrants.watch.put_out += 1;
                    }
                }
            }
            self.damage.lift_pieces(
                LocalFrame::at(jet.place),
                (rules.throws_within_m, jet.high_m * 0.5),
                rules.lifts_n,
                context.ports.physics.as_mut(),
            );
            if looks {
                self.car_fires.wet(jet.place, rules.douses_within_m);
            }
            // What only wells up throws nobody off their feet.
            if jet.high_m >= THROWS_FROM_M {
                self.throw_off(jet.place, context);
            }
            true
        });
        self.hydrants.jets = jets;
        self.hydrants.watch.running = self.hydrants.jets.len();
        context.world.insert_resource(self.hydrants.watch);
    }

    /// The trees that burn within so many metres of a place.
    pub(super) fn burning_beside(&self, place: Geodetic, within_m: f64) -> Vec<(TileId, u32)> {
        let frame = LocalFrame::at(place);
        self.ground
            .built_tiles()
            .flat_map(|tile| {
                let trees = tile.trees.iter().enumerate();
                trees.map(move |(index, tree)| (tile.id, index as u32, tree.point))
            })
            .filter(|(.., point)| {
                let at =
                    Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, place.height_m);
                frame.to_local(at.to_ecef()).length() < within_m
            })
            .filter(|(tile, index, _)| {
                let key = Damage::tree_key(*index);
                key.kind == ObjectKind::Tree && self.damage.book.condition(*tile, key).burning
            })
            .map(|(tile, index, _)| (tile, index))
            .collect()
    }

    /// Takes the players who walk into the water at a place off their feet.
    fn throw_off(&mut self, place: Geodetic, context: &mut ServerContext<'_>) {
        let within_m = self.hydrants.rules.throws_within_m;
        let conflict = self.town.conflict;
        let frame = LocalFrame::at(place);
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for player in self.players.values_mut() {
            let on_foot = player.world_known
                && player.driving.is_none()
                && player.riding.is_none()
                && player.air.is_none()
                && !player.is_carried()
                && player.character.mode == Mode::OnFoot
                && player.character.is_alive();
            if !on_foot || player.composure.is_down() {
                continue;
            }
            let off = frame.to_local(player.place.to_ecef());
            let off_m = off.x.hypot(off.z);
            if off_m > within_m || !(-0.5..2.0).contains(&off.y) {
                continue;
            }
            if !player
                .composure
                .knock(conflict.knock_least_m_s.max(1.0) * 2.0, &conflict)
            {
                continue;
            }
            // Back the way they came, or north when they stand right over it.
            let aside = if off_m > 0.05 {
                DVec3::new(off.x / off_m, 0.0, off.z / off_m)
            } else {
                DVec3::new(0.0, 0.0, -1.0)
            };
            player.fall = Some(Fall {
                velocity: frame.up.as_vec3() * THROWS_M_S.0
                    + frame.direction_to_world(aside).as_vec3() * THROWS_M_S.1,
                topple: STRUCK_LOW,
                facing_rad: player.character.facing_rad,
            });
            player.said = Some(("The water threw you off your feet.".to_owned(), until_s));
            self.hydrants.watch.thrown += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a broken hydrant threw a player off their feet",
            );
        }
    }
}
