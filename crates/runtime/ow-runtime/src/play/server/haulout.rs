//! Sea lions and harbour seals asleep on the beach.
//!
//! Some stretches of beach have a few sea lions on them, most of all at night, and
//! some harbour seals, which go sooner and more slowly. They
//! lie just above the water until someone comes near or the tide reaches them, and
//! then go down the sand and swim off. They are not back until everyone has gone
//! away from there.

use super::PlayServer;
use super::beast::{beast_body, beast_transform};
use super::wildlife::{cell_of, figure_of, size_of, spot_of};
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::Appearance;
use ow_wildlife::{HauloutRules, Species, heave_rad, turned_rad};
use std::collections::BTreeSet;
use std::f64::consts::{PI, TAU};

/// How many cells around a player are looked at, each way.
const CELLS_AROUND: i64 = 1;
/// How near a player the place must be for them to be put out, how near it may not
/// be, and how far from everyone they are taken away, in metres.
const APPEAR_WITHIN_M: f64 = 300.0;
const NOT_WITHIN_M: f64 = 45.0;
const VANISH_BEYOND_M: f64 = 420.0;
/// How far from the middle of its cell the water's edge is looked for, and how far
/// apart the places looked at are, in metres.
const EDGE_WITHIN_M: f64 = 150.0;
const LOOKED_EVERY_M: f64 = 3.0;
/// How many ways it is looked for.
const WAYS: u32 = 16;
/// How high over the sea they lie, and how high over it the sand may be where they
/// are wet, in metres.
const LIES_OVER_SEA_M: f64 = 0.7;
const WET_M: f64 = 0.08;
/// The steepest sand they lie on, as metres up for each metre along.
const STEEPEST: f64 = 0.28;
/// How far they stay from buildings and piers, in metres.
const CLEAR_M: f64 = 12.0;
/// How far apart they lie along the beach, in metres.
const APART_M: f64 = 1.9;
/// From how deep they swim, and how deep it is where they are out of sight, in
/// metres.
const SWIMS_FROM_M: f64 = 0.5;
const GONE_AT_M: f64 = 2.6;
/// How much of its height one that swims has under water, and how much deeper it
/// goes for each metre of depth, in metres.
const SWIMS_LOW: f64 = 0.7;
const DIVES_PER_M: f64 = 0.45;
/// The longest one is on its way before it is taken away, in seconds.
const LONGEST_S: f64 = 90.0;
/// How near someone must be for them to be solid, in metres.
const SOLID_WITHIN_M: f64 = 60.0;
/// How often the beaches are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// Which of the places of a cell is theirs: none that other animals have.
const PLACE: u8 = 40;

/// The sea lions on the beaches of a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HauloutWatch {
    /// Where each one is.
    pub places: Vec<Geodetic>,
    /// How many of them are on their way to the water or in it.
    pub leaving: usize,
    /// How many have swum off in this session.
    pub swam_off: u32,
}

/// One sea lion or seal.
struct Basker {
    entity: Entity,
    body: Option<BodyId>,
    place: Geodetic,
    heading_rad: f64,
    /// How long it has been on its way to the water, in seconds, if it is.
    going_s: Option<f64>,
}

/// Those that lie together.
struct Haulout {
    species: Species,
    cell: (i64, i64),
    /// A frame where they lie, and the compass direction to the sea, in radians.
    frame: LocalFrame,
    seaward_rad: f64,
    baskers: Vec<Basker>,
}

/// The sea lions on the beaches.
pub(super) struct Haulouts {
    pub(super) rules: HauloutRules,
    now: Vec<Haulout>,
    /// The cells they have left while somebody was about.
    left: BTreeSet<(i64, i64)>,
    swam_off: u32,
}

impl Haulouts {
    pub(super) fn new(rules: HauloutRules) -> Self {
        Self {
            rules,
            now: Vec::new(),
            left: BTreeSet::new(),
            swam_off: 0,
        }
    }

    /// Where each one is.
    pub(super) fn places(&self) -> impl Iterator<Item = Geodetic> {
        self.now
            .iter()
            .flat_map(|haulout| &haulout.baskers)
            .map(|basker| basker.place)
    }
}

/// The level unit way of a compass direction in radians.
fn way(heading_rad: f64) -> DVec3 {
    DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos())
}

impl PlayServer {
    /// The height of the ground at a point of a frame, and where that is.
    fn sand_at(&self, frame: &LocalFrame, at: DVec3) -> Option<(f64, Geodetic)> {
        let place = Geodetic::from_ecef(frame.to_world(DVec3::new(at.x, 0.0, at.z)));
        let height_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)?;
        let place = Geodetic::new(place.latitude_rad, place.longitude_rad, height_m);
        Some((height_m, place))
    }

    /// The place on the beach nearest to a spot where sea lions can lie, and the
    /// compass direction from it to the sea, in radians.
    pub(super) fn bed_near(&self, spot: Geodetic) -> Option<(Geodetic, f64)> {
        let sea_m = self.config.ocean.level_m();
        let frame = LocalFrame::at(spot);
        let (here_m, _) = self.sand_at(&frame, DVec3::ZERO)?;
        let starts_dry = here_m > sea_m + LIES_OVER_SEA_M;
        let steps = (EDGE_WITHIN_M / LOOKED_EVERY_M) as u32;
        let (heading_rad, edge_m) = (1..=steps).find_map(|step| {
            let out_m = f64::from(step) * LOOKED_EVERY_M;
            (0..WAYS).find_map(|number| {
                let heading_rad = f64::from(number) / f64::from(WAYS) * TAU;
                let (height_m, _) = self.sand_at(&frame, way(heading_rad) * out_m)?;
                let is_dry = height_m > sea_m + LIES_OVER_SEA_M;
                (is_dry != starts_dry).then_some((heading_rad, out_m))
            })
        })?;
        let (dry_m, seaward_rad) = if starts_dry {
            (edge_m - LOOKED_EVERY_M, heading_rad)
        } else {
            (edge_m, heading_rad + PI)
        };
        let at = way(heading_rad) * dry_m;
        let (height_m, bed) = self.sand_at(&frame, at)?;
        // Sand that goes down to the water and up behind them gently, not a wall
        // of rocks or a quay.
        let sea = way(seaward_rad);
        let is_beach = [-2.0, -1.0, 1.0, 2.0].into_iter().all(|part: f64| {
            let along_m = part * LOOKED_EVERY_M;
            self.sand_at(&frame, at + sea * along_m)
                .is_some_and(|(there_m, _)| (there_m - height_m).abs() < STEEPEST * along_m.abs())
        });
        let is_clear = [0.0, 1.0, 2.0].into_iter().all(|part: f64| {
            self.sand_at(&frame, at + sea * (part * CLEAR_M))
                .is_some_and(|(_, place)| self.is_clear_of_buildings(place, CLEAR_M))
        });
        (is_beach && is_clear).then_some((bed, seaward_rad))
    }

    /// Puts sea lions on the beaches near the players that have some at this hour,
    /// and takes those away that nobody is near any more.
    fn look_for_haulouts(&mut self, players: &[Geodetic], context: &mut ServerContext<'_>) {
        let hour = self.hour(context.clock.simulated_seconds());
        let rules = self.haulouts.rules;
        let nearest_m = |at: DVec3| {
            players
                .iter()
                .map(|player| player.to_ecef().distance(at))
                .fold(f64::MAX, f64::min)
        };
        let world = &mut *context.world;
        let physics = context.ports.physics.as_mut();
        self.haulouts.now.retain_mut(|haulout| {
            let stays = nearest_m(haulout.frame.origin) <= VANISH_BEYOND_M;
            if !stays {
                for basker in &mut haulout.baskers {
                    if let Some(body) = basker.body.take() {
                        let _ = physics.remove_body(body);
                    }
                    world.despawn(basker.entity);
                }
            }
            stays && !haulout.baskers.is_empty()
        });
        let mut cells = BTreeSet::new();
        for player in players {
            let (row, column) = cell_of(*player);
            for d_row in -CELLS_AROUND..=CELLS_AROUND {
                for d_column in -CELLS_AROUND..=CELLS_AROUND {
                    cells.insert((row + d_row, column + d_column));
                }
            }
        }
        self.haulouts.left.retain(|cell| cells.contains(cell));
        for cell in cells {
            if self.haulouts.left.contains(&cell)
                || self.haulouts.now.iter().any(|there| there.cell == cell)
            {
                continue;
            }
            let mut rng = super::wildlife::cell_rng((cell.0, cell.1, PLACE));
            let spot = spot_of((cell.0, cell.1, PLACE), &mut rng);
            if !rules.is_out(rng.next_f64(), hour) {
                continue;
            }
            let Some((bed, seaward_rad)) = self.bed_near(spot) else {
                continue;
            };
            let away_m = nearest_m(bed.to_ecef());
            if !(NOT_WITHIN_M..=APPEAR_WITHIN_M).contains(&away_m) {
                continue;
            }
            let frame = LocalFrame::at(bed);
            let species = rules.species(rng.next_f64());
            let baskers = self.lie_down(species, &frame, seaward_rad, &mut rng, context);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{}s on the sand {away_m:.0} m from a player: {}, at {:.6}, {:.6}",
                    species.name(),
                    baskers.len(),
                    bed.latitude_rad.to_degrees(),
                    bed.longitude_rad.to_degrees()
                ),
            );
            self.haulouts.now.push(Haulout {
                species,
                cell,
                frame,
                seaward_rad,
                baskers,
            });
        }
    }

    /// Lays some down side by side along the beach.
    fn lie_down(
        &self,
        species: Species,
        frame: &LocalFrame,
        seaward_rad: f64,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) -> Vec<Basker> {
        let count = self.haulouts.rules.how_many(rng.next_f64());
        let along = way(seaward_rad + PI / 2.0);
        (0..count)
            .filter_map(|number| {
                let beside_m = (f64::from(number) - f64::from(count - 1) * 0.5) * APART_M;
                let at = along * (beside_m + rng.range(-0.2, 0.2))
                    + way(seaward_rad) * rng.range(-0.8, 0.8);
                // Any way round, though most with the head up the beach.
                let heading_rad = seaward_rad + PI + rng.range(-1.1, 1.1);
                let (_, place) = self.sand_at(frame, at)?;
                let (entity, _) = spawn_replicated(
                    context.world,
                    beast_transform(place, heading_rad, 0.0),
                    Appearance::Figure {
                        kind: figure_of(species),
                        size: size_of(species),
                        color: species.color(),
                        ground_drop: 0.0,
                        dents: ow_session::Dents::NONE,
                    },
                );
                Some(Basker {
                    entity,
                    body: None,
                    place,
                    heading_rad,
                    going_s: None,
                })
            })
            .collect()
    }

    /// One tick of the sea lions on the beaches.
    pub(super) fn step_haulouts(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let players: Vec<Geodetic> = self
            .players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place)
            .collect();
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            self.look_for_haulouts(&players, context);
        }
        let mut haulouts = std::mem::take(&mut self.haulouts.now);
        for haulout in &mut haulouts {
            self.step_haulout(haulout, &players, dt, context);
        }
        self.haulouts.now = haulouts;
        let baskers = || self.haulouts.now.iter().flat_map(|there| &there.baskers);
        let watch = HauloutWatch {
            places: baskers().map(|basker| basker.place).collect(),
            leaving: baskers().filter(|there| there.going_s.is_some()).count(),
            swam_off: self.haulouts.swam_off,
        };
        context.world.insert_resource(watch);
    }

    fn step_haulout(
        &mut self,
        haulout: &mut Haulout,
        players: &[Geodetic],
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let sea_m = self.config.ocean.level_m();
        let rules = self.haulouts.rules;
        let players: Vec<DVec3> = players.iter().map(|player| player.to_ecef()).collect();
        let nearest_m = |at: DVec3| {
            players
                .iter()
                .map(|player| player.distance(at))
                .fold(f64::MAX, f64::min)
        };
        let (shy_m, shuffles_m_s) = rules.manners(haulout.species);
        // One that goes takes the others with it.
        let is_disturbed = haulout.baskers.iter().any(|basker| {
            basker.place.height_m < sea_m + WET_M || nearest_m(basker.place.to_ecef()) < shy_m
        });
        let is_first = haulout.baskers.iter().all(|there| there.going_s.is_none());
        if is_disturbed && is_first && !haulout.baskers.is_empty() {
            self.haulouts.left.insert(haulout.cell);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "the {}s on the sand make for the water",
                    haulout.species.name()
                ),
            );
            for basker in &mut haulout.baskers {
                basker.going_s = Some(0.0);
            }
        }
        let size = size_of(haulout.species);
        let world = &mut *context.world;
        let physics = context.ports.physics.as_mut();
        let solid = physics.capabilities().shape_casts;
        let mut swam_off = 0;
        haulout.baskers.retain_mut(|basker| {
            let mut pitch_rad = 0.0;
            if let Some(been_s) = basker.going_s {
                let going_s = been_s + dt;
                basker.going_s = Some(going_s);
                let deep_m = sea_m - basker.ground_m(&haulout.frame, self).unwrap_or(sea_m);
                let is_afloat = deep_m > SWIMS_FROM_M;
                let is_gone = deep_m > GONE_AT_M || going_s > LONGEST_S;
                if is_gone {
                    swam_off += 1;
                    if let Some(body) = basker.body.take() {
                        let _ = physics.remove_body(body);
                    }
                    world.despawn(basker.entity);
                    return false;
                }
                basker.heading_rad = turned_rad(basker.heading_rad, haulout.seaward_rad, dt);
                let speed_m_s = if is_afloat {
                    rules.swims_m_s
                } else {
                    pitch_rad = heave_rad(going_s);
                    shuffles_m_s
                };
                let at = haulout.frame.to_local(basker.place.to_ecef())
                    + way(basker.heading_rad) * (speed_m_s.max(0.1) * dt);
                if let Some((ground_m, place)) = self.sand_at(&haulout.frame, at) {
                    let deep_m = (sea_m - ground_m).max(0.0);
                    let floats_m = sea_m
                        - f64::from(size.y) * SWIMS_LOW
                        - (deep_m - SWIMS_FROM_M) * DIVES_PER_M;
                    basker.place = Geodetic {
                        height_m: floats_m.max(ground_m),
                        ..place
                    };
                }
            }
            let transform = beast_transform(basker.place, basker.heading_rad, pitch_rad);
            if solid && nearest_m(transform.translation) < SOLID_WITHIN_M {
                match basker.body {
                    Some(body) if basker.going_s.is_some() => {
                        let _ = physics.set_body_transform(body, transform);
                    }
                    Some(_) => {}
                    None => basker.body = beast_body(physics, transform, size),
                }
            } else if let Some(body) = basker.body.take() {
                let _ = physics.remove_body(body);
            }
            if basker.going_s.is_some()
                && let Some(shown) = world.get_mut::<Transform>(basker.entity)
            {
                *shown = transform;
            }
            true
        });
        self.haulouts.swam_off += swam_off;
    }
}

impl Basker {
    /// The height of the ground under it, in metres.
    fn ground_m(&self, frame: &LocalFrame, server: &PlayServer) -> Option<f64> {
        let at = frame.to_local(self.place.to_ecef());
        server.sand_at(frame, at).map(|(height_m, _)| height_m)
    }
}
