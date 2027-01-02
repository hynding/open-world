//! Rattlesnakes in the hills.
//!
//! Some squares of wild land have one, beside a footpath if there is any, in air that
//! is warm enough. It rattles at whoever comes near, bites whoever stays closer than
//! it will have, and crawls off out of sight afterwards or when it has had enough. It
//! is not back until everyone has gone away from there. A bite never kills.

use super::PlayServer;
use super::beast::beast_transform;
use super::wildlife::{cell_of, cell_rng, spot_of};
use crate::{ServerContext, spawn_replicated};
use ow_bodies::Region;
use ow_built::{Nearby, RoadKind};
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, SeededRng, Transform, Vec3, wrap_angle};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_wildlife::{Snake, SnakeMood, SnakeRules};
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// How many squares around a player are looked at, each way.
const CELLS_AROUND: i64 = 1;
/// How near a player the place must be for one to be put out, how near it may not be,
/// and how far from everyone it is taken away, in metres.
const APPEAR_WITHIN_M: f64 = 160.0;
const NOT_WITHIN_M: f64 = 25.0;
const VANISH_BEYOND_M: f64 = 220.0;
/// How far from a footpath one lies, and how far off a path is looked for, in metres.
const BESIDE_PATH_M: f64 = 1.6;
const PATH_WITHIN_M: f64 = 140.0;
/// How far they stay from buildings, in metres, and how steep the ground may be, as
/// metres up for each metre along.
const CLEAR_M: f64 = 25.0;
const STEEPEST: f64 = 0.45;
/// How high over the sea they live, in metres.
const OVER_SEA_M: f64 = 8.0;
/// How far one crawls off before it is under a bush, in metres.
const CRAWLS_M: f64 = 7.0;
/// How long the players are told of one, in seconds, and how sore a leg a bite
/// leaves, 0 to 1.
const TOLD_FOR_S: f64 = 5.0;
const SORE_LEG: f64 = 0.5;
/// How often the hills are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// Which of the places of a square is theirs: none that other animals have.
const PLACE: u8 = 41;
/// How large one is stretched out and coiled up, in metres.
const STRETCHED_M: Vec3 = Vec3::new(0.26, 0.055, 1.05);
const COILED_M: Vec3 = Vec3::new(0.42, 0.3, 0.42);
/// The colour of its back.
const COLOR: [f32; 4] = [0.36, 0.28, 0.16, 1.0];

/// The rattlesnakes of a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SnakeWatch {
    /// Where each one is and what it is doing.
    pub snakes: Vec<(Geodetic, SnakeMood)>,
    /// How many times one has begun to rattle in this session.
    pub warnings: u32,
    /// How many times one has bitten somebody.
    pub bites: u32,
}

struct Lying {
    entity: Entity,
    cell: (i64, i64),
    snake: Snake,
    place: Geodetic,
    heading_rad: f64,
    /// How far it has crawled off, in metres.
    crawled_m: f64,
}

/// The rattlesnakes in the hills.
pub(super) struct Snakes {
    pub(super) rules: SnakeRules,
    now: Vec<Lying>,
    /// The squares they have crawled off in while somebody was about.
    left: BTreeSet<(i64, i64)>,
    warnings: u32,
    bites: u32,
}

impl Snakes {
    pub(super) fn new(rules: SnakeRules) -> Self {
        Self {
            rules,
            now: Vec::new(),
            left: BTreeSet::new(),
            warnings: 0,
            bites: 0,
        }
    }
}

fn look_of(mood: SnakeMood) -> Appearance {
    let (kind, size) = match mood {
        SnakeMood::Rattling => (StandIn::SnakeRattling, COILED_M),
        SnakeMood::Lying | SnakeMood::Going => (StandIn::Snake, STRETCHED_M),
    };
    Appearance::Figure {
        kind,
        size,
        color: COLOR,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}

impl PlayServer {
    /// The place beside the footpath nearest to a spot, or the spot where there is
    /// none, if a snake can lie there.
    fn sunny_spot(&self, spot: Geodetic, rng: &mut SeededRng) -> Option<Geodetic> {
        let frame = LocalFrame::at(spot);
        let on_map = |latitude_deg: f64, longitude_deg: f64| {
            let place = Geodetic::from_degrees(latitude_deg, longitude_deg, 0.0);
            let at = frame.to_local(place.to_ecef());
            DVec3::new(at.x, 0.0, at.z)
        };
        let nearby = Nearby::new(spot, PATH_WITHIN_M);
        let tiles = self.ground.built_tiles_near(spot, PATH_WITHIN_M);
        let paths = tiles.flat_map(|tile| {
            let paths = tile.roads.iter().filter(|road| road.kind == RoadKind::Path);
            paths.flat_map(|road| {
                road.points.windows(2).filter_map(|pair| match pair {
                    [a, b] if nearby.may_meet([&a.point, &b.point]) => {
                        Some((a.point, b.point, f64::from(road.width_m)))
                    }
                    _ => None,
                })
            })
        });
        let side = if rng.next_f64() < 0.5 { 1.0 } else { -1.0 };
        let beside = paths
            .map(|(a, b, width_m)| {
                let from = on_map(a.latitude_deg, a.longitude_deg);
                let along = on_map(b.latitude_deg, b.longitude_deg) - from;
                (from + along * 0.5, along, width_m)
            })
            .filter(|(middle, along, _)| middle.length() < PATH_WITHIN_M && along.length() > 0.5)
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()))
            .map(|(middle, along, width_m)| {
                let across = DVec3::new(-along.z, 0.0, along.x).normalize_or(DVec3::X);
                middle + across * (side * (width_m * 0.5 + BESIDE_PATH_M))
            });
        let at = beside.unwrap_or(DVec3::ZERO);
        let height_at = |at: DVec3| {
            let place = Geodetic::from_ecef(frame.to_world(at));
            let height_m = self
                .ground
                .height_m(place.latitude_rad, place.longitude_rad)?;
            Some(Geodetic { height_m, ..place })
        };
        let place = height_at(at)?;
        let is_gentle = [DVec3::X, DVec3::Z].into_iter().all(|way| {
            height_at(at + way * 2.0)
                .is_some_and(|there| (there.height_m - place.height_m).abs() < STEEPEST * 2.0)
        });
        let is_wild = place.height_m > self.config.ocean.level_m() + OVER_SEA_M
            && self.is_clear_of_buildings(place, CLEAR_M);
        (is_gentle && is_wild).then_some(place)
    }

    /// How one lies at a place with its head toward a compass direction in radians:
    /// flat on the ground, however that slopes.
    fn lying_at(&self, place: Geodetic, heading_rad: f64) -> Transform {
        let frame = LocalFrame::at(place);
        let rises = |way: DVec3| {
            let height_at = |at: DVec3| {
                let there = Geodetic::from_ecef(frame.to_world(at));
                self.ground
                    .height_m(there.latitude_rad, there.longitude_rad)
            };
            let half = way * (f64::from(STRETCHED_M.z) * 0.5);
            match (height_at(half), height_at(half * -1.0)) {
                (Some(there), Some(back)) => ((there - back) / f64::from(STRETCHED_M.z)).atan(),
                _ => 0.0,
            }
        };
        let (sin, cos) = heading_rad.sin_cos();
        let pitch_rad = rises(DVec3::new(sin, 0.0, -cos));
        let roll_rad = rises(DVec3::new(cos, 0.0, sin));
        let level = beast_transform(place, heading_rad, pitch_rad);
        level.with_rotation(level.rotation * Quat::from_rotation_z(roll_rad as f32))
    }

    fn look_for_snakes(&mut self, players: &[Geodetic], context: &mut ServerContext<'_>) {
        let skies = self.skies();
        let rules = self.snakes.rules;
        let nearest_m = |place: Geodetic| {
            players
                .iter()
                .map(|player| player.to_ecef().distance(place.to_ecef()))
                .fold(f64::MAX, f64::min)
        };
        let world = &mut *context.world;
        self.snakes.now.retain(|one| {
            let stays = nearest_m(one.place) <= VANISH_BEYOND_M;
            if !stays {
                world.despawn(one.entity);
            }
            stays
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
        self.snakes.left.retain(|cell| cells.contains(cell));
        for cell in cells {
            if self.snakes.left.contains(&cell)
                || self.snakes.now.iter().any(|one| one.cell == cell)
            {
                continue;
            }
            let mut rng = cell_rng((cell.0, cell.1, PLACE));
            let spot = spot_of((cell.0, cell.1, PLACE), &mut rng);
            if !rules.is_out(rng.next_f64(), skies.at(spot.to_ecef()).temperature_c) {
                continue;
            }
            let Some(place) = self.sunny_spot(spot, &mut rng) else {
                continue;
            };
            let away_m = nearest_m(place);
            if !(NOT_WITHIN_M..=APPEAR_WITHIN_M).contains(&away_m) {
                continue;
            }
            let heading_rad = rng.range(-PI, PI);
            let snake = Snake::default();
            let (entity, _) = spawn_replicated(
                context.world,
                self.lying_at(place, heading_rad),
                look_of(snake.mood()),
            );
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a rattlesnake lies {away_m:.0} m from a player, at {:.6}, {:.6}",
                    place.latitude_rad.to_degrees(),
                    place.longitude_rad.to_degrees()
                ),
            );
            self.snakes.now.push(Lying {
                entity,
                cell,
                snake,
                place,
                heading_rad,
                crawled_m: 0.0,
            });
        }
    }

    /// One tick of the rattlesnakes.
    pub(super) fn step_snakes(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            let players: Vec<Geodetic> = self
                .players
                .values()
                .filter(|player| player.world_known)
                .map(|player| player.place)
                .collect();
            self.look_for_snakes(&players, context);
        }
        let rules = self.snakes.rules;
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let mut snakes = std::mem::take(&mut self.snakes.now);
        snakes.retain_mut(|one| {
            let at = one.place.to_ecef();
            let nearest = self
                .players
                .iter()
                .filter(|(_, player)| {
                    player.world_known
                        && player.driving.is_none()
                        && player.riding.is_none()
                        && player.air.is_none()
                        && player.character.mode == Mode::OnFoot
                        && player.character.is_alive()
                })
                .map(|(peer, player)| (player.place.to_ecef().distance(at), *peer))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let away_m = nearest.map_or(f64::MAX, |(away_m, _)| away_m);
            let before = one.snake.mood();
            let strikes = one.snake.step(dt, away_m, &rules);
            let mood = one.snake.mood();
            let player = nearest.and_then(|(_, peer)| self.players.get_mut(&peer));
            if let Some(player) = player {
                let to = LocalFrame::at(one.place).to_local(player.place.to_ecef());
                let toward_rad = to.x.atan2(-to.z);
                if mood == SnakeMood::Rattling {
                    one.heading_rad = toward_rad;
                }
                let mut say = |words: &str| {
                    player.said = Some((words.to_owned(), until_s));
                };
                if strikes {
                    say("A rattlesnake bit you. Rest until it passes.");
                    // Bites hurt, and never take the last of anyone's health.
                    let full = self.character_rules.health;
                    let least = self.town.strike.health_least.clamp(0.0, 1.0) * full;
                    let left = (player.character.health - rules.bite_harm * full).max(least);
                    player.character.health = player.character.health.min(left);
                    player.fighter.injuries.harm(Region::Legs, SORE_LEG);
                    self.snakes.bites += 1;
                } else if before == SnakeMood::Lying && mood == SnakeMood::Rattling {
                    say("A rattlesnake is warning you. Step back.");
                    self.snakes.warnings += 1;
                }
                if before != SnakeMood::Going && mood == SnakeMood::Going {
                    one.heading_rad = wrap_angle(toward_rad + PI);
                    self.snakes.left.insert(one.cell);
                }
            }
            if strikes {
                let telemetry = &mut context.ports.telemetry;
                telemetry.log(Severity::Info, "play", "a rattlesnake bit a player");
            }
            if before != mood {
                if mood == SnakeMood::Rattling {
                    let telemetry = &mut context.ports.telemetry;
                    telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("a rattlesnake rattles at a player {away_m:.1} m off"),
                    );
                }
                if let Some(look) = context.world.get_mut::<Appearance>(one.entity) {
                    *look = look_of(mood);
                }
            }
            if mood == SnakeMood::Going {
                let went_m = rules.crawls_m_s.max(0.05) * dt;
                one.crawled_m += went_m;
                if one.crawled_m > CRAWLS_M {
                    context.world.despawn(one.entity);
                    return false;
                }
                let ahead = DVec3::new(one.heading_rad.sin(), 0.0, -one.heading_rad.cos());
                let next = LocalFrame::at(one.place).to_world(ahead * went_m);
                let next = Geodetic::from_ecef(next);
                let ground_m = self.ground.height_m(next.latitude_rad, next.longitude_rad);
                one.place = Geodetic {
                    height_m: ground_m.unwrap_or(one.place.height_m),
                    ..next
                };
            }
            if let Some(shown) = context.world.get_mut(one.entity) {
                *shown = self.lying_at(one.place, one.heading_rad);
            }
            true
        });
        self.snakes.now = snakes;
        context.world.insert_resource(SnakeWatch {
            snakes: self
                .snakes
                .now
                .iter()
                .map(|one| (one.place, one.snake.mood()))
                .collect(),
            warnings: self.snakes.warnings,
            bites: self.snakes.bites,
        });
    }
}
