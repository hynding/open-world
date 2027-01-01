//! The games of a festival: some of the places for stalls beside the footpath have booths where
//! things are thrown for prizes, and one where something is guessed.
//!
//! How they go is the same as on the pier (`super::super::pier`). Here is where they stand and
//! what they are made of. They come and go with the stalls of their market.

use super::buskers::{is_in_building, is_on_road};
use super::festival::{along, faces};
use super::market::{LEVEL_WITHIN_M, is_by_tree, solid_of};
use super::{Town, apart};
use crate::garland_mesh::color_of;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::{GameSpot, GameStand, ServerContext, spawn_replicated};
use ow_agents::Festival;
use ow_assembly::{Piece, PieceShape};
use ow_entity::Entity;
use ow_games::PierGameKind;
use ow_geo::Geodetic;
use ow_math::Vec3;
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape};
use std::f64::consts::{FRAC_PI_2, PI};

/// How far before the middle of a stall's place the front edge of a booth is, in metres.
const FRONT_AHEAD_M: f64 = 1.4;
/// How far behind its front edge a booth reaches, and half as far as it is wide, in metres.
const BACK_M: f64 = 3.35;
const HALF_M: f64 = 1.5;
/// How far the middle of a booth stays from the trunks of trees, in metres.
const CLEAR_OF_TREES_M: f64 = 2.4;
/// What is solid of a booth: the counter, the walls beside it and that at the back. The middle of
/// each as it is seen from the front edge, and its size, in metres.
const SOLID: [(Vec3, Vec3); 4] = [
    (Vec3::new(0.0, 0.47, -0.25), Vec3::new(3.0, 0.94, 0.5)),
    (Vec3::new(-1.47, 1.35, -1.85), Vec3::new(0.06, 2.7, 2.9)),
    (Vec3::new(1.47, 1.35, -1.85), Vec3::new(0.06, 2.7, 2.9)),
    (Vec3::new(0.0, 1.35, -3.24), Vec3::new(3.0, 2.7, 0.06)),
];
/// What there is to play: along the street in this order.
const GAMES: [Option<PierGameKind>; 4] = [
    Some(PierGameKind::Bottles),
    None,
    Some(PierGameKind::Rings),
    Some(PierGameKind::Balloons),
];
/// The colours the booths are painted in, as linear red, green, blue and alpha.
const PAINTS: [[f32; 4]; 2] = [[0.6, 0.05, 0.05, 1.0], [0.05, 0.2, 0.55, 1.0]];

/// A place for a booth: the middle of its front edge, and the compass direction whoever plays
/// there looks.
type Spot = (Geodetic, f64);

/// The booths of a market.
#[derive(Default)]
pub(super) struct Booths {
    /// Which places among the shops have a booth at a festival, and where it stands, once that
    /// has been looked for.
    pub(super) spots: Option<Vec<(usize, Spot)>>,
    /// The festival they are there for.
    up: Option<Festival>,
    /// Their places among the games of the world.
    games: Vec<usize>,
    entities: Vec<Entity>,
    solid: Vec<BodyId>,
}

impl Booths {
    /// Whether a booth takes the place of a stall at a festival.
    pub(super) fn has(&self, stall: usize) -> bool {
        let spots = self.spots.iter().flatten();
        spots.into_iter().any(|(index, _)| *index == stall)
    }
}

impl Town {
    /// Finds where booths can stand in each market that has not been looked over.
    pub(super) fn look_for_booths(&mut self, ground: &GroundTiles) {
        let mut found = Vec::new();
        for (number, market) in self.markets.iter().enumerate() {
            if market.booths.spots.is_some() || !self.stretches.contains_key(&market.tile) {
                continue;
            }
            let stalls = market.stalls.clone();
            let count = stalls.len();
            let mut spots: Vec<(usize, Spot)> = Vec::new();
            for place in 0..GAMES.len() {
                // Spread over the street, each where there is room near by.
                let wanted = (place * 2 + 1) * count / (GAMES.len() * 2);
                let near = [0, 1, -1].into_iter().filter_map(|off: isize| {
                    let at = wanted.checked_add_signed(off).filter(|at| *at < count)?;
                    Some(stalls.start + at)
                });
                let mut free = near.filter(|index| spots.iter().all(|(taken, _)| taken != index));
                let spot = free.find_map(|index| Some((index, self.booth_at(index, ground)?)));
                spots.extend(spot);
            }
            found.push((number, spots));
        }
        for (number, spots) in found {
            if let Some(market) = self.markets.get_mut(number) {
                market.booths.spots = Some(spots);
            }
        }
    }

    /// Where a booth stands in the place of a stall, if there is room for it.
    fn booth_at(&self, index: usize, ground: &GroundTiles) -> Option<Spot> {
        let unit = self.shops.get(index)?;
        let faces_rad = faces(unit.counter, unit.door);
        let on_ground = |mut at: Geodetic| {
            at.height_m = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m)?;
            Some(at)
        };
        let front = on_ground(along(unit.counter, faces_rad, FRONT_AHEAD_M))?;
        let middle = along(front, faces_rad, -BACK_M * 0.5);
        let corners = [0.0, BACK_M].into_iter().flat_map(|back_m| {
            [-HALF_M, 0.0, HALF_M].map(|aside_m| {
                let aside = along(front, faces_rad + FRAC_PI_2, aside_m);
                along(aside, faces_rad, -back_m)
            })
        });
        let is_free = corners.into_iter().all(|corner| {
            on_ground(corner).is_some_and(|corner| {
                (corner.height_m - front.height_m).abs() < LEVEL_WITHIN_M
                    && !is_on_road(&self.stretches, corner)
                    && !is_in_building(ground, corner)
            })
        });
        let mut doors = self.shops.iter().filter(|unit| unit.is_indoors());
        let is_by_door = doors.any(|unit| apart(unit.door, middle).0 < BACK_M);
        (is_free && !is_by_door && !is_by_tree(ground, middle, CLEAR_OF_TREES_M))
            .then_some((front, faces_rad + PI))
    }
}

/// A piece of a stand as it is sent, if it is a model or a box.
fn sent(piece: &Piece) -> Option<Appearance> {
    let shape = match piece.shape {
        PieceShape::Box => PrimitiveShape::Cuboid,
        PieceShape::Prop(prop) => PrimitiveShape::Prop(prop),
        _ => return None,
    };
    Some(Appearance::Primitive {
        shape,
        size: piece.size,
        color: piece.color,
    })
}

impl PlayServer {
    /// Has booths stand in each market that is out for a festival, and nowhere else. The stalls
    /// of a market come and go unseen, and these with them.
    pub(super) fn settle_booths(&mut self, context: &mut ServerContext<'_>) {
        let has_games = self.town.festival.games >= 0.5 && self.pier.has_games();
        for market in 0..self.town.markets.len() {
            let Some(market) = self.town.markets.get_mut(market) else {
                continue;
            };
            let wanted = market.out_for.filter(|_| has_games);
            if wanted == market.booths.up {
                continue;
            }
            let booths = &mut market.booths;
            for game in booths.games.drain(..) {
                self.pier.take_down(game, context.world);
            }
            for entity in booths.entities.drain(..) {
                context.world.despawn(entity);
            }
            for body in booths.solid.drain(..) {
                let _ = context.ports.physics.remove_body(body);
            }
            booths.up = wanted;
            let Some(festival) = wanted else {
                continue;
            };
            let spots = booths.spots.clone().unwrap_or_default();
            for (number, (_, (at, looks_rad))) in spots.iter().enumerate() {
                let (stand, paint) = match GAMES[number % GAMES.len()] {
                    Some(kind) => (GameStand::Game(kind), PAINTS[number / 2 % PAINTS.len()]),
                    None => (GameStand::Guess(festival), color_of(festival)),
                };
                let seen = Self::person_transform(*at, *looks_rad);
                let spot = GameSpot {
                    stand,
                    at: Vec3::ZERO,
                    turned_rad: 0.0,
                };
                for piece in spot.pieces(paint) {
                    let Some(look) = sent(&piece) else {
                        continue;
                    };
                    let mut place = seen;
                    place.translation += seen.rotation.rotate(piece.center).as_dvec3();
                    place.rotation = seen.rotation * piece.rotation;
                    let entity = spawn_replicated(context.world, place, look).0;
                    booths.entities.push(entity);
                }
                let physics = context.ports.physics.as_mut();
                let solid = solid_of(physics, *at, *looks_rad, &SOLID);
                booths.solid.extend(solid);
                booths.games.push(self.pier.put_up(spot, seen, *looks_rad));
                let line = format!(
                    "at the {} {} is played at {:.6}, {:.6}, looking {:.0} degrees",
                    festival.name(),
                    GAMES[number % GAMES.len()].map_or("a guessing game", PierGameKind::name),
                    at.latitude_deg(),
                    at.longitude_deg(),
                    looks_rad.to_degrees().rem_euclid(360.0)
                );
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
        }
    }
}
