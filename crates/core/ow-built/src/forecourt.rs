//! The forecourts of gas stations: where cars stand beside the pumps, and what a driver has to
//! keep clear of on the way there.
//!
//! The map gives the pumps under a station's roof. Cars stand along the rows they are in, on
//! both sides of each pump. Everybody who holds the same tile works out the same places.

use crate::fittings::{Fitting, FittingKind};
use crate::tile::{BuiltTile, GeoPoint, Roof};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::hypot;

/// Pumps this near each other belong to one station, in metres.
const ONE_STATION_M: f64 = 32.0;
/// The next pump of a row is at most this far off, in metres.
const IN_A_ROW_M: f64 = 7.5;
/// How far the middle of a car is from the middle of the pump it stands at, in metres.
const BESIDE_PUMP_M: f64 = 1.85;
/// What is farther than this from the middle of a station is not on its forecourt, in metres.
const FORECOURT_M: f64 = 55.0;
/// How far from its middle a pump reaches, and the post of a roof beside its corner, the trunk
/// of a tree and anything else on a post, in metres.
const PUMP_REACHES_M: f64 = 0.6;
const POST_REACHES_M: f64 = 0.3;
const TRUNK_REACHES_M: f64 = 0.4;

/// A place for a car beside a pump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PumpBay {
    /// Where the middle of the car is, in metres east and north of the station's middle.
    pub at_m: (f64, f64),
    /// The way the row runs there, as a compass direction in radians. A car stands this way
    /// or the other way round.
    pub heading_rad: f64,
    /// Where the pump stands, in the same metres.
    pub pump_m: (f64, f64),
    /// The number of the pump among the fittings of the tile.
    pub pump: u32,
}

/// The forecourt of a gas station.
#[derive(Debug, Clone, PartialEq)]
pub struct Forecourt {
    /// The middle of its pumps, on the ground: all its metres are measured from here.
    pub middle: Geodetic,
    /// The places at its pumps that a car can stand in.
    pub bays: Vec<PumpBay>,
    /// What stands there on a post: where, and how far it reaches, in metres.
    posts: Vec<((f64, f64), f64)>,
    /// The walls, fences and hedges there, as lines.
    walls: Vec<((f64, f64), (f64, f64))>,
}

/// How far a point is from a line between two others, in metres.
fn from_line_m(at: (f64, f64), (a, b): ((f64, f64), (f64, f64))) -> f64 {
    let way = (b.0 - a.0, b.1 - a.1);
    let long_2 = way.0 * way.0 + way.1 * way.1;
    let on = ((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1) / long_2.max(1e-9);
    let on = on.clamp(0.0, 1.0);
    hypot(at.0 - a.0 - way.0 * on, at.1 - a.1 - way.1 * on)
}

/// The line between each corner of an outline and the next, and back to the first.
fn sides(outline: &[(f64, f64)]) -> impl Iterator<Item = ((f64, f64), (f64, f64))> + '_ {
    let next = outline.iter().cycle().skip(1);
    outline.iter().zip(next).map(|(a, b)| (*a, *b))
}

impl Forecourt {
    /// How far a place is from the nearest thing a car would run into, in metres. Places are
    /// in metres east and north of the station's middle.
    pub fn room_m(&self, at_m: (f64, f64)) -> f64 {
        let posts = self.posts.iter();
        let posts = posts.map(|(post, reach)| hypot(post.0 - at_m.0, post.1 - at_m.1) - reach);
        let walls = self.walls.iter().map(|wall| from_line_m(at_m, *wall));
        posts.chain(walls).fold(f64::INFINITY, f64::min)
    }

    /// The station whose pumps are these, the first of which is `first`.
    fn around(tile: &BuiltTile, things: &[Fitting], pumps: &[&Fitting], first: &Fitting) -> Self {
        let place = |point: GeoPoint, height_m: f64| {
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, height_m)
        };
        let from_first = LocalFrame::at(place(first.point, f64::from(first.base_m)));
        let of = |frame: &LocalFrame, point: GeoPoint| {
            let at = frame.to_local(place(point, frame_height_m(first)).to_ecef());
            (at.x, -at.z)
        };
        let share = 1.0 / pumps.len().max(1) as f64;
        let middle = pumps.iter().fold((0.0, 0.0), |sum, pump| {
            let at = of(&from_first, pump.point);
            (sum.0 + at.0 * share, sum.1 + at.1 * share)
        });
        let middle =
            Geodetic::from_ecef(from_first.to_world(ow_math::DVec3::new(middle.0, 0.0, -middle.1)));
        let frame = LocalFrame::at(middle);
        let local = |point: GeoPoint| of(&frame, point);
        let is_near = |at: &(f64, f64)| hypot(at.0, at.1) < FORECOURT_M;

        let mut posts: Vec<((f64, f64), f64)> = Vec::new();
        let mut walls: Vec<((f64, f64), (f64, f64))> = Vec::new();
        let mut roofs: Vec<Vec<(f64, f64)>> = Vec::new();
        for building in &tile.buildings {
            let outline: Vec<(f64, f64)> = building.footprint.iter().map(|at| local(*at)).collect();
            if !outline.iter().any(is_near) {
                continue;
            }
            if building.roof == Roof::Deck {
                posts.extend(outline.iter().map(|corner| (*corner, POST_REACHES_M)));
                roofs.push(outline);
            } else {
                walls.extend(sides(&outline));
            }
        }
        for barrier in &tile.barriers {
            let line: Vec<(f64, f64)> = barrier.points.iter().map(|at| local(at.point)).collect();
            if line.iter().any(is_near) {
                walls.extend(line.windows(2).filter_map(|pair| match pair {
                    [a, b] => Some((*a, *b)),
                    _ => None,
                }));
            }
        }
        posts.extend(
            tile.trees
                .iter()
                .map(|tree| (local(tree.point), TRUNK_REACHES_M))
                .chain(things.iter().map(|thing| {
                    let (wide_m, deep_m, _) = thing.kind.size_m();
                    let reach_m = match thing.kind {
                        FittingKind::Pump => PUMP_REACHES_M,
                        _ => wide_m.max(deep_m) * 0.5,
                    };
                    (local(thing.point), reach_m)
                }))
                .filter(|(at, _)| is_near(at)),
        );

        let stands: Vec<(u32, (f64, f64))> = pumps
            .iter()
            .map(|pump| (pump.number, local(pump.point)))
            .collect();
        let mut bays = Vec::new();
        for (number, at) in &stands {
            let way = way_of_row(*at, &stands, &roofs);
            for side in [-1.0, 1.0] {
                bays.push(PumpBay {
                    at_m: (
                        at.0 + way.1 * BESIDE_PUMP_M * side,
                        at.1 - way.0 * BESIDE_PUMP_M * side,
                    ),
                    heading_rad: way.0.atan2(way.1),
                    pump_m: *at,
                    pump: *number,
                });
            }
        }
        Self {
            middle,
            bays,
            posts,
            walls,
        }
    }
}

/// The height the places round a pump are measured at, in metres.
fn frame_height_m(pump: &Fitting) -> f64 {
    f64::from(pump.base_m)
}

/// The way the row of a pump runs, east and north, one metre long: towards the next pump of
/// it, or else along the longest side of the roof it stands under.
fn way_of_row(
    at: (f64, f64),
    pumps: &[(u32, (f64, f64))],
    roofs: &[Vec<(f64, f64)>],
) -> (f64, f64) {
    let to = |other: &(f64, f64)| (other.0 - at.0, other.1 - at.1);
    let next = pumps
        .iter()
        .map(|(_, other)| to(other))
        .filter(|way| (0.1..IN_A_ROW_M).contains(&hypot(way.0, way.1)))
        .min_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)));
    let along_roof = || {
        let nearest = roofs.iter().min_by(|a, b| {
            let away = |roof: &[(f64, f64)]| {
                sides(roof)
                    .map(|side| from_line_m(at, side))
                    .fold(f64::INFINITY, f64::min)
            };
            away(a).total_cmp(&away(b))
        })?;
        sides(nearest)
            .map(|(a, b)| (b.0 - a.0, b.1 - a.1))
            .max_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)))
    };
    let way = next.or_else(along_roof).unwrap_or((1.0, 0.0));
    let long_m = hypot(way.0, way.1).max(1e-9);
    (way.0 / long_m, way.1 / long_m)
}

/// The forecourts of a tile's gas stations, given what stands along its streets.
pub fn forecourts(tile: &BuiltTile, things: &[Fitting]) -> Vec<Forecourt> {
    let mut left: Vec<&Fitting> = things
        .iter()
        .filter(|thing| thing.kind == FittingKind::Pump)
        .collect();
    let mut found = Vec::new();
    while let Some(first) = left.first().copied() {
        let place = |thing: &Fitting| {
            Geodetic::from_degrees(thing.point.latitude_deg, thing.point.longitude_deg, 0.0)
                .to_ecef()
        };
        let here = place(first);
        let (pumps, others): (Vec<&Fitting>, Vec<&Fitting>) = left
            .into_iter()
            .partition(|thing| place(thing).distance(here) < ONE_STATION_M);
        left = others;
        found.push(Forecourt::around(tile, things, &pumps, first));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fittings::fittings;
    use crate::tile::Standing;
    use ow_geo::TileId;

    /// A tile with a row of three pumps running east, 6.5 m apart, and nothing else.
    fn station() -> (BuiltTile, Vec<Fitting>) {
        let id = TileId::containing(16, 34.02_f64.to_radians(), -118.49_f64.to_radians());
        let middle = id.bounds().center();
        let frame = LocalFrame::at(middle);
        let mut tile = BuiltTile::empty(id);
        for pump in 0..3 {
            let east_m = f64::from(pump) * 6.5;
            let at = Geodetic::from_ecef(frame.to_world(ow_math::DVec3::new(east_m, 0.0, 0.0)));
            tile.standing.push(Standing {
                kind: FittingKind::Pump,
                point: GeoPoint::new(at.longitude_deg(), at.latitude_deg()),
                base_m: 10.0,
                heading_rad: None,
            });
        }
        let things = fittings(&tile, &[]);
        (tile, things)
    }

    #[test]
    fn cars_stand_on_both_sides_of_each_pump_along_the_row() {
        let (tile, things) = station();
        let found = forecourts(&tile, &things);
        assert_eq!(found.len(), 1);
        let court = &found[0];
        assert_eq!(court.bays.len(), 6);
        for bay in &court.bays {
            let along = bay.heading_rad.sin().abs();
            assert!(along > 0.999, "{bay:?}");
            // Beside the pump, and clear of it by more than half a car.
            let off_m = (bay.at_m.0 - bay.pump_m.0).hypot(bay.at_m.1 - bay.pump_m.1);
            assert!((off_m - BESIDE_PUMP_M).abs() < 1e-6);
            assert!(court.room_m(bay.at_m) > 1.0);
        }
        assert!(court.room_m(court.bays[0].pump_m) < 0.0);
    }

    #[test]
    fn a_tile_without_pumps_has_no_forecourt() {
        let id = TileId::containing(16, 34.02_f64.to_radians(), -118.49_f64.to_radians());
        let tile = BuiltTile::empty(id);
        assert!(forecourts(&tile, &fittings(&tile, &[])).is_empty());
    }
}
