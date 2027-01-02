//! The car wash of a gas station: an arch with brushes that a car is driven into, where there is
//! room for it beside the pumps and a straight way in and out.

use super::{FROM_TREES_M, Footing, IsLevel, YardThing, Yards, bounds, is_within};
use crate::fittings::FittingKind;
use crate::outdoors::OutdoorKind;
use crate::paint::Plan;
use crate::tile::{BuiltTile, GeoPoint, Roof};
use crate::works::distance_to_line;
use ow_math::hypot;

/// How far to each side of its middle the legs of the arch of a car wash stand, in metres.
pub const CAR_WASH_LEG_AT_M: f64 = 1.75;
/// Half of how wide and of how deep such a leg is, in metres.
pub const CAR_WASH_LEG_HALF_M: (f64, f64) = (0.125, 0.3);

/// Pumps this near each other belong to one station, in metres.
const ONE_STATION_M: f64 = 32.0;
/// The least pumps a station with a car wash has. Of one that lies across the edge of a tile only
/// the larger part may have one.
const LEAST_PUMPS: usize = 2;
/// How far from the middle of the pumps the arch may be, and how far apart the places that are
/// tried are, in metres.
const WITHIN_M: f64 = 30.0;
const TRIED_EVERY_M: f64 = 1.5;
/// How far the arch keeps from a pump, so that cars stand there and pass, in metres.
const FROM_PUMPS_M: f64 = 7.0;
/// Half the width and half the length of the lane through it that is kept free, in metres.
const LANE_HALF_M: Plan = (1.9, 8.0);
/// The same of the way from the lane to the pumps, and how near a pump that ends, in metres.
const WAY_HALF_M: f64 = 1.5;
const TO_PUMP_M: f64 = 3.0;
/// How far the arch keeps from the edges of streets, in metres.
const FROM_ROADS_M: f64 = 3.0;
/// How far a car in the lane passes from the posts of a roof, and from a fence, in metres.
const FROM_POSTS_M: f64 = 0.5;
/// How much of the lane, before and behind the arch, has to be level with it, in metres from
/// its middle.
const LEVEL_HALF_M: Plan = (1.9, 3.0);
/// How far apart places are that are looked at along a way, in metres.
const LOOKED_AT_EVERY_M: f64 = 0.75;

/// What a car would run into near a station.
struct About {
    /// The middles of the pumps.
    pumps: Vec<Plan>,
    /// The corners of roofs that stand on posts.
    posts: Vec<Plan>,
}

/// The pumps of a tile, those of a station together.
fn stations(tile: &BuiltTile, local: &dyn Fn(GeoPoint) -> Plan) -> Vec<Vec<Plan>> {
    let pumps = tile.standing.iter();
    let pumps = pumps.filter(|thing| thing.kind == FittingKind::Pump);
    let mut left: Vec<Plan> = pumps.map(|pump| local(pump.point)).collect();
    let mut found = Vec::new();
    while let Some(first) = left.first().copied() {
        let (near, others) = left
            .into_iter()
            .partition(|at| hypot(at.0 - first.0, at.1 - first.1) < ONE_STATION_M);
        left = others;
        found.push(near);
    }
    found
}

/// The compass direction from one pump to the one nearest it, in radians.
fn way_of(pumps: &[Plan]) -> f64 {
    let Some(first) = pumps.first() else {
        return 0.0;
    };
    let to = |at: &Plan| (at.0 - first.0, at.1 - first.1);
    let ways = pumps.iter().skip(1).map(to);
    let nearest = ways.min_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)));
    nearest.map_or(0.0, |way| way.0.atan2(way.1))
}

impl About {
    fn of(yards: &Yards<'_>, local: &dyn Fn(GeoPoint) -> Plan, pumps: Vec<Plan>) -> Self {
        let near = bounds(&pumps, WITHIN_M + LANE_HALF_M.1 * 2.0);
        let decks = yards.tile.buildings.iter();
        let posts = decks
            .filter(|building| building.roof == Roof::Deck)
            .flat_map(|deck| deck.footprint.iter().map(|corner| local(*corner)))
            .filter(|corner| is_within(near, *corner))
            .collect();
        Self { pumps, posts }
    }

    /// Whether a car passes from one place to another without running into anything, with so
    /// much room on both sides, in metres.
    fn is_free(&self, yards: &Yards<'_>, (from, to): (Plan, Plan), half_m: f64) -> bool {
        let way = (to.0 - from.0, to.1 - from.1);
        let long_m = hypot(way.0, way.1).max(1e-6);
        let aside = (way.1 / long_m, -way.0 / long_m);
        let steps = (long_m / LOOKED_AT_EVERY_M).ceil().max(1.0) as u32;
        (0..=steps).all(|step| {
            let share = f64::from(step) / f64::from(steps);
            [-1.0, 0.0, 1.0].into_iter().all(|side| {
                let at = (
                    from.0 + way.0 * share + aside.0 * half_m * side,
                    from.1 + way.1 * share + aside.1 * half_m * side,
                );
                is_within(yards.edge, at)
                    && yards.clear.is_clear_of_trees_and_houses(at, FROM_TREES_M)
            })
        }) && self
            .posts
            .iter()
            .all(|post| distance_to_line(*post, from, to) > half_m + FROM_POSTS_M)
            && yards.taken.iter().all(|thing| {
                distance_to_line(thing.at, from, to) > half_m + thing.half_m.0.min(thing.half_m.1)
            })
            && yards.fences.iter().all(|(_, line)| {
                line.windows(2).all(|pair| match pair {
                    [a, b] => {
                        !crosses((*a, *b), (from, to))
                            && [*a, *b]
                                .iter()
                                .all(|end| distance_to_line(*end, from, to) > half_m)
                    }
                    _ => true,
                })
            })
    }

    /// Whether there is a straight way from an end of the lane to one of the pumps.
    fn is_reached(&self, yards: &Yards<'_>, end: Plan) -> bool {
        self.pumps.iter().any(|pump| {
            let way = (pump.0 - end.0, pump.1 - end.1);
            let long_m = hypot(way.0, way.1).max(1e-6);
            let share = ((long_m - TO_PUMP_M) / long_m).max(0.0);
            let near = (end.0 + way.0 * share, end.1 + way.1 * share);
            self.is_free(yards, (end, near), WAY_HALF_M)
        })
    }

    /// Whether the arch may stand there.
    fn holds(&self, yards: &Yards<'_>, arch: &Footing) -> bool {
        let is_off_pumps = self
            .pumps
            .iter()
            .all(|pump| hypot(pump.0 - arch.at.0, pump.1 - arch.at.1) > FROM_PUMPS_M);
        let lane = Footing {
            half_m: LANE_HALF_M,
            ..*arch
        };
        let ends = (lane.place(0.0, -1.0, 0.0), lane.place(0.0, 1.0, 0.0));
        let is_off_paths = yards.paths.iter().all(|(near, line, half_m)| {
            !is_within(*near, arch.at)
                || line.windows(2).all(|pair| match pair {
                    [a, b] => distance_to_line(arch.at, *a, *b) > half_m + arch.half_m.0,
                    _ => true,
                })
        });
        is_off_pumps
            && is_off_paths
            && yards.has_ground(arch, FROM_ROADS_M, &[])
            && self.is_free(yards, ends, LANE_HALF_M.0)
            && (self.is_reached(yards, ends.0) || self.is_reached(yards, ends.1))
    }
}

/// Whether two lines cross.
fn crosses((a, b): (Plan, Plan), (c, d): (Plan, Plan)) -> bool {
    let side = |from: Plan, to: Plan, at: Plan| {
        (to.0 - from.0) * (at.1 - from.1) - (to.1 - from.1) * (at.0 - from.0)
    };
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// Puts a car wash by each gas station that has room for one, as near its pumps as it goes.
pub(super) fn furnish(
    yards: &mut Yards<'_>,
    local: &dyn Fn(GeoPoint) -> Plan,
    point_at: &dyn Fn(Plan) -> GeoPoint,
    is_level: IsLevel<'_>,
    found: &mut Vec<YardThing>,
) {
    let (wide_m, deep_m, _) = OutdoorKind::CarWashArch.size_m();
    for pumps in stations(yards.tile, local) {
        if pumps.len() < LEAST_PUMPS {
            continue;
        }
        let share = 1.0 / pumps.len().max(1) as f64;
        let middle = pumps.iter().fold((0.0, 0.0), |sum, at| {
            (sum.0 + at.0 * share, sum.1 + at.1 * share)
        });
        let way_rad = way_of(&pumps);
        let about = About::of(yards, local, pumps);
        let (sin, cos) = way_rad.sin_cos();
        let steps = (WITHIN_M / TRIED_EVERY_M) as i32;
        let mut tried: Vec<(f64, Plan)> = (-steps..=steps)
            .flat_map(|along| (-steps..=steps).map(move |aside| (along, aside)))
            .map(|(along, aside)| {
                let (along_m, aside_m) = (
                    f64::from(along) * TRIED_EVERY_M,
                    f64::from(aside) * TRIED_EVERY_M,
                );
                let at = (
                    middle.0 + sin * along_m + cos * aside_m,
                    middle.1 + cos * along_m - sin * aside_m,
                );
                (hypot(along_m, aside_m), at)
            })
            .filter(|(away_m, _)| (FROM_PUMPS_M..=WITHIN_M).contains(away_m))
            .collect();
        tried.sort_by(|a, b| a.0.total_cmp(&b.0));
        let arch = tried.iter().find_map(|(_, at)| {
            [way_rad, way_rad + std::f64::consts::FRAC_PI_2]
                .into_iter()
                .map(|heading_rad| Footing {
                    at: *at,
                    heading_rad,
                    half_m: (wide_m * 0.5, deep_m * 0.5),
                })
                .find(|arch| {
                    let stands = Footing {
                        half_m: LEVEL_HALF_M,
                        ..*arch
                    };
                    let thing = super::thing_at(OutdoorKind::CarWashArch, &stands, point_at);
                    about.holds(yards, arch) && is_level(&thing.corners)
                })
        });
        let Some(arch) = arch else { continue };
        let lane = Footing {
            half_m: LANE_HALF_M,
            ..arch
        };
        let level = Footing {
            half_m: LEVEL_HALF_M,
            ..arch
        };
        // Nobody puts anything into the way of the cars.
        yards.taken.push(lane);
        found.push(super::thing_at(OutdoorKind::CarWashArch, &level, point_at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::{Building, METRES_PER_DEGREE, Standing};
    use crate::yards::yard_things;

    /// A station with two pumps in a row to the east, and a shop 12 m north of them.
    fn station() -> (BuiltTile, impl Fn(f64, f64) -> GeoPoint) {
        let id = ow_geo::TileId::containing(15, 34.02_f64.to_radians(), -118.49_f64.to_radians());
        let middle = id.bounds().center();
        let (south, west) = (
            middle.latitude_rad.to_degrees(),
            middle.longitude_rad.to_degrees(),
        );
        let east = METRES_PER_DEGREE * south.to_radians().cos();
        let at = move |east_m: f64, north_m: f64| {
            GeoPoint::new(west + east_m / east, south + north_m / METRES_PER_DEGREE)
        };
        let mut tile = BuiltTile::empty(id);
        for east_m in [-3.0, 3.0] {
            tile.standing.push(Standing {
                kind: FittingKind::Pump,
                point: at(east_m, 0.0),
                base_m: 10.0,
                heading_rad: None,
            });
        }
        tile.buildings.push(Building {
            footprint: vec![at(-9.0, 12.0), at(9.0, 12.0), at(9.0, 20.0), at(-9.0, 20.0)],
            base_m: 10.0,
            height_m: 4.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 190, 180],
            roof_color: [120, 90, 80],
            purpose: crate::Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        });
        (tile, at)
    }

    fn washes(tile: &BuiltTile) -> Vec<YardThing> {
        let mut things = yard_things(tile, &|_| true);
        things.retain(|thing| thing.kind == OutdoorKind::CarWashArch);
        things
    }

    fn metres(from: GeoPoint, at: GeoPoint) -> Plan {
        let east = METRES_PER_DEGREE * from.latitude_deg.to_radians().cos();
        (
            (at.longitude_deg - from.longitude_deg) * east,
            (at.latitude_deg - from.latitude_deg) * METRES_PER_DEGREE,
        )
    }

    #[test]
    fn a_gas_station_with_room_has_one_car_wash_clear_of_its_pumps() {
        let (tile, at) = station();
        let found = washes(&tile);
        assert_eq!(found.len(), 1);
        let (east_m, north_m) = metres(at(0.0, 0.0), found[0].point);
        for pump_m in [-3.0, 3.0] {
            assert!(hypot(east_m - pump_m, north_m) > FROM_PUMPS_M);
        }
        assert!(hypot(east_m, north_m) < 14.0, "{east_m} {north_m}");
        assert!(washes(&BuiltTile::empty(tile.id)).is_empty());
        // On a slope it stands nowhere.
        let sloping = yard_things(&tile, &|_| false);
        assert!(!sloping.contains(&found[0]));
    }

    #[test]
    fn walls_round_a_station_leave_no_room_for_one() {
        let (mut tile, at) = station();
        let mut wall = |west_m: f64, south_m: f64, east_m: f64, north_m: f64| {
            let mut house = tile.buildings[0].clone();
            house.footprint = vec![
                at(west_m, south_m),
                at(east_m, south_m),
                at(east_m, north_m),
                at(west_m, north_m),
            ];
            tile.buildings.push(house);
        };
        wall(-40.0, -40.0, 40.0, -6.0);
        wall(-40.0, 6.0, 40.0, 11.0);
        wall(-40.0, -6.0, -9.0, 6.0);
        wall(9.0, -6.0, 40.0, 6.0);
        assert!(washes(&tile).is_empty());
    }
}
