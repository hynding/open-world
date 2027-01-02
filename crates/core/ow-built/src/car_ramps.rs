//! Ways up through garages for cars: a ramp from each floor to the next, walls round the edge
//! of every floor that is off the ground, and bays painted on them.
//!
//! The map has the outline of a garage and how high it is, and the tile a slab for each of its
//! floors. Where the ramps go is worked out from that when the tile is read, the same for
//! everybody: they lie over one another in a strip along one side of the garage that is cut out
//! of its floors, so that who comes up on a floor drives along it to where the next ramp begins.
//! Each is a lane on a bridge, so that it is drawn, driven on and walked up like one. A garage
//! that is too small for ramps stays as the map has it.

use crate::car_park::{dot, each_area, left_of, point_at};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{
    Barrier, BarrierKind, BuiltTile, GeoPoint, PavedArea, PavedKind, Road, RoadKind, RoadPoint,
    Roof,
};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::length_2d;
use ow_math::polygon::{holds_point, signed_area_m2};

/// How wide the strip along the side of a garage is that ramps lie in, in metres, and how wide
/// the lane is on a ramp there, so that its deck fills the strip.
const STRIP_M: f64 = 6.9;
const LANE_M: f32 = 2.9;
/// How much a ramp climbs for each metre along it, if there is room, and at most.
const CLIMBS: f64 = 0.14;
const CLIMBS_AT_MOST: f64 = 0.21;
/// The shortest and the longest ramp, in metres.
const RAMP_M: (f64, f64) = (14.0, 34.0);
/// How much floor there is at least beyond either end of the ramps to turn on, and beside them
/// to drive from one to the next, in metres.
const TURNS_M: f64 = 6.5;
const DRIVES_M: f64 = 6.0;
/// The same of what is kept free of bays, which is more: a car comes round in some ten metres.
const NO_BAYS_M: (f64, f64) = (7.5, 8.8);
/// How far before its foot the lane to the lowest ramp begins at least and at most, in metres:
/// at the edge of the garage if that lies between, for there it is driven into.
const BEGINS_M: (f64, f64) = (5.0, 60.0);
/// How far from the middle of that lane piles stand, in metres.
const LANE_FREE_M: f64 = 2.2;
/// How far apart the piles are that stand along the strip, how far from its ends the first and
/// the last do, and how far beside it, in metres.
const PILES_ALONG_M: f64 = 6.0;
const PILES_FROM_ENDS_M: f64 = 1.0;
const PILES_BESIDE_M: f64 = 0.35;
/// How far apart the places are that are tried along a side, and those where it is looked
/// whether there is floor, in metres.
const TRIED_M: f64 = 1.0;
const LOOKED_M: f64 = 2.0;
/// How high the wall round a floor is, and how far in from the edge its middle stands, in
/// metres.
const WALL_M: f32 = 1.0;
const WALL_IN_M: f64 = 0.12;
/// The shortest piece of wall, in metres.
const WALL_LEAST_M: f64 = 0.5;
/// How much the strip that is cut out of a floor may be off from how wide it was made, in metres.
const STRIP_OFF_M: f64 = 0.05;

/// The floors of one garage that are off the ground, and how the ground lies under it.
struct Stack {
    /// The numbers of the slabs in the tile, from the lowest up.
    slabs: Vec<usize>,
    corners: Vec<Plan>,
    ground_m: f64,
    rise: Plan,
}

/// Where the ramps of a garage go.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Strip {
    /// Which side it is along, by the corner that side begins with.
    side: usize,
    /// The way the side runs and the way into the garage from it, each one metre long.
    along: Plan,
    inward: Plan,
    /// How far along the side the strip begins and ends, in metres.
    from_m: f64,
    to_m: f64,
    /// Whether cars climb against the way the side runs.
    is_back: bool,
}

fn plus(at: Plan, along: Plan, along_m: f64, inward: Plan, in_m: f64) -> Plan {
    (
        at.0 + along.0 * along_m + inward.0 * in_m,
        at.1 + along.1 * along_m + inward.1 * in_m,
    )
}

impl Strip {
    /// A place by how far along the side and how far in from it that is, in metres.
    fn at(&self, corners: &[Plan], along_m: f64, in_m: f64) -> Plan {
        let from = corners.get(self.side).copied().unwrap_or_default();
        plus(from, self.along, along_m, self.inward, in_m)
    }

    /// The outline with a piece cut out along this side: the strip, and `more_m` of what is
    /// beyond its ends and beside it.
    fn cut_out(&self, corners: &[Plan], more_m: (f64, f64)) -> Vec<Plan> {
        let (from_m, to_m) = (self.from_m - more_m.0, self.to_m + more_m.0);
        let in_m = STRIP_M + more_m.1;
        let notch = [(from_m, 0.0), (from_m, in_m), (to_m, in_m), (to_m, 0.0)]
            .map(|(along_m, in_m)| self.at(corners, along_m, in_m));
        let (before, after) = corners.split_at((self.side + 1).min(corners.len()));
        before.iter().chain(&notch).chain(after).copied().collect()
    }

    /// Where a ramp begins and ends along the side, in metres.
    fn climb_m(&self) -> (f64, f64) {
        if self.is_back {
            (self.to_m, self.from_m)
        } else {
            (self.from_m, self.to_m)
        }
    }
}

/// How far each garage's floors are from the ground and from each other.
impl Stack {
    fn ground_at_m(&self, at: Plan) -> f64 {
        self.ground_m + dot(self.rise, at)
    }

    /// The best place for its ramps: on the longest side that has room, as near to the middle of
    /// that as may be. `tops_m` is how high each floor is.
    fn strip(&self, tops_m: &[f64]) -> Option<Strip> {
        let first_m = *tops_m.first()?;
        let steepest_m = tops_m
            .iter()
            .zip(tops_m.iter().skip(1))
            .map(|(low, high)| high - low)
            .fold(0.0, f64::max);
        let mut sides: Vec<(usize, Plan, f64)> = self
            .corners
            .iter()
            .zip(self.corners.iter().cycle().skip(1))
            .enumerate()
            .map(|(side, (a, b))| (side, (b.0 - a.0, b.1 - a.1)))
            .map(|(side, way)| (side, way, length_2d(way.0, way.1)))
            .filter(|(_, _, long_m)| *long_m >= RAMP_M.0 + 2.0 * TURNS_M)
            .collect();
        sides.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        sides.into_iter().find_map(|(side, way, long_m)| {
            let along = (way.0 / long_m, way.1 / long_m);
            let places = ((long_m - RAMP_M.0 - 2.0 * TURNS_M) / TRIED_M) as u32;
            let off_m = |strip: &Strip| ((strip.from_m + strip.to_m) - long_m).abs();
            (0..=places)
                .flat_map(|place| [false, true].map(|is_back| (place, is_back)))
                .filter_map(|(place, is_back)| {
                    let from_m = TURNS_M + f64::from(place) * TRIED_M;
                    let strip = Strip {
                        side,
                        along,
                        inward: left_of(along),
                        from_m,
                        to_m: from_m,
                        is_back,
                    };
                    self.lengthened(strip, long_m, (first_m, steepest_m))
                })
                .filter(|strip| self.has_floor_round(strip))
                .min_by(|a, b| off_m(a).total_cmp(&off_m(b)))
        })
    }

    /// A strip as long as its ramps need, or `None` if there is no room for that.
    fn lengthened(
        &self,
        strip: Strip,
        long_m: f64,
        (first_m, steepest_m): (f64, f64),
    ) -> Option<Strip> {
        let room_m = (long_m - TURNS_M - strip.from_m).min(RAMP_M.1);
        // How high the ground is at its foot depends on how long it is, if only a little.
        let mut ramp_m = RAMP_M.0;
        for _ in 0..3 {
            let to_m = strip.from_m + ramp_m;
            let foot_m = if strip.is_back { to_m } else { strip.from_m };
            let foot = strip.at(&self.corners, foot_m, STRIP_M * 0.5);
            let rises_m = (first_m - self.ground_at_m(foot)).max(steepest_m);
            ramp_m = (rises_m / CLIMBS).max(RAMP_M.0).min(room_m);
            if rises_m > ramp_m * CLIMBS_AT_MOST || rises_m <= 0.0 {
                return None;
            }
        }
        Some(Strip {
            to_m: strip.from_m + ramp_m,
            ..strip
        })
    }

    /// Whether there is floor all round a strip, as far as cars need it.
    fn has_floor_round(&self, strip: &Strip) -> bool {
        let (from_m, to_m) = (strip.from_m - TURNS_M, strip.to_m + TURNS_M);
        let steps = |long_m: f64| (long_m / LOOKED_M).ceil().max(1.0) as u32;
        let (along, across) = (steps(to_m - from_m), steps(STRIP_M + DRIVES_M));
        (0..=along).all(|step| {
            let along_m = from_m + (to_m - from_m) * f64::from(step) / f64::from(along);
            (0..=across).all(|step| {
                let in_m = (STRIP_M + DRIVES_M) * f64::from(step) / f64::from(across);
                // A hand's breadth in from the side itself.
                holds_point(
                    &self.corners,
                    strip.at(&self.corners, along_m, in_m.max(0.1)),
                )
            })
        })
    }
}

/// The strip that was cut out of a floor for ramps, if one was. `corners` are those of its
/// outline, counter-clockwise, in metres.
fn strip_cut(corners: &[Plan]) -> Option<Strip> {
    let count = corners.len();
    let corner = |index: usize| corners.get(index % count.max(1)).copied();
    (0..count).find_map(|side| {
        // From the edge in to the strip's far side, along that and out to the edge again.
        let (a, b, c, d) = (
            corner(side)?,
            corner(side + 1)?,
            corner(side + 2)?,
            corner(side + 3)?,
        );
        let way = |from: Plan, to: Plan| (to.0 - from.0, to.1 - from.1);
        let (goes_in, along, goes_out) = (way(a, b), way(b, c), way(c, d));
        let long_m = length_2d(along.0, along.1);
        if long_m < RAMP_M.0 - STRIP_OFF_M {
            return None;
        }
        let along = (along.0 / long_m, along.1 / long_m);
        let inward = left_of(along);
        let is_strip = [(goes_in, 1.0), (goes_out, -1.0)].iter().all(|(way, to)| {
            (dot(*way, inward) * to - STRIP_M).abs() < STRIP_OFF_M
                && dot(*way, along).abs() < STRIP_OFF_M
        });
        is_strip.then_some(Strip {
            side,
            along,
            inward,
            from_m: 0.0,
            to_m: long_m,
            is_back: false,
        })
    })
}

/// Has the piles of a floor stand out of the way of cars that come up or go down its ramps, if
/// it has any: none where they turn round, and a row along the ramps in their place, which
/// those rest on too. `corners` are those of its outline, counter-clockwise, in metres.
pub(crate) fn clear_piles(piles: &mut Vec<Plan>, corners: &[Plan]) {
    let Some(strip) = strip_cut(corners) else {
        return;
    };
    let from = corners.get(strip.side).copied().unwrap_or_default();
    let (aside_m, deep_m) = NO_BAYS_M;
    piles.retain(|pile| {
        let off = (pile.0 - from.0, pile.1 - from.1);
        let (along_m, in_m) = (dot(off, strip.along), dot(off, strip.inward));
        let is_round =
            (-aside_m..strip.to_m + aside_m).contains(&along_m) && in_m < STRIP_M + deep_m;
        !is_round && (in_m - STRIP_M * 0.5).abs() > LANE_FREE_M
    });
    let long_m = strip.to_m - 2.0 * PILES_FROM_ENDS_M;
    let gaps = (long_m / PILES_ALONG_M).ceil().max(1.0) as u32;
    piles.extend((0..=gaps).map(|pile| {
        let along_m = PILES_FROM_ENDS_M + long_m * f64::from(pile) / f64::from(gaps);
        strip.at(corners, along_m, STRIP_M + PILES_BESIDE_M)
    }));
}

/// The garages of a tile with floors over the ground.
fn stacks(tile: &BuiltTile) -> Vec<Stack> {
    let mut found = Vec::new();
    each_area(tile, &mut |_, laid, frame| {
        if laid.area.kind != PavedKind::Garage {
            return;
        }
        let (ground_m, rise) = laid.plane();
        let mut slabs: Vec<(usize, f32)> = Vec::new();
        let mut outline: Option<&Vec<GeoPoint>> = None;
        for (index, building) in tile.buildings.iter().enumerate() {
            if building.roof != Roof::Deck || building.footprint.len() < 4 {
                continue;
            }
            let is_same = match outline {
                Some(outline) => *outline == building.footprint,
                None => {
                    let corners = plans_of(frame, &building.footprint);
                    let count = corners.len() as f64;
                    let sum = corners
                        .iter()
                        .fold((0.0, 0.0), |sum, at| (sum.0 + at.0, sum.1 + at.1));
                    let middle = (sum.0 / count, sum.1 / count);
                    let alike_m2 = (signed_area_m2(&corners).abs()
                        - signed_area_m2(&laid.corners).abs())
                    .abs();
                    alike_m2 < 2.0 && laid.outline.holds(middle)
                }
            };
            if is_same {
                outline = Some(&building.footprint);
                slabs.push((index, building.base_m));
            }
        }
        let Some(outline) = outline else { return };
        slabs.sort_by(|a, b| a.1.total_cmp(&b.1));
        found.push(Stack {
            slabs: slabs.into_iter().map(|slab| slab.0).collect(),
            corners: plans_of(frame, outline),
            ground_m,
            rise,
        });
    });
    found
}

fn plans_of(frame: &LocalFrame, outline: &[GeoPoint]) -> Vec<Plan> {
    let plan = |point: &GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    outline.iter().map(plan).collect()
}

/// The walls round a floor whose outline is cut out for the ramps. `opens` are the numbers of
/// its sides that have none.
fn walls(frame: &LocalFrame, corners: &[Plan], opens: &[usize], height_m: f32) -> Vec<Barrier> {
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    sides
        .enumerate()
        .filter(|(side, _)| !opens.contains(side))
        .filter_map(|(_, (a, b))| {
            let way = (b.0 - a.0, b.1 - a.1);
            let long_m = length_2d(way.0, way.1);
            if long_m < WALL_LEAST_M {
                return None;
            }
            let along = (way.0 / long_m, way.1 / long_m);
            let point = |along_m: f64| RoadPoint {
                point: point_at(frame, plus(*a, along, along_m, left_of(along), WALL_IN_M)),
                height_m,
            };
            Some(Barrier {
                kind: BarrierKind::Wall,
                points: vec![point(WALL_IN_M), point(long_m - WALL_IN_M)],
                height_m: WALL_M,
            })
        })
        .collect()
}

/// Gives the garages of a tile that have room for them ramps from floor to floor, walls round
/// each floor and bays on it. Whoever reads a tile does so once, before anything else is made
/// of it. Returns how many garages have ramps.
pub fn lay_car_ramps(tile: &mut BuiltTile) -> usize {
    let is_garage = |area: &PavedArea| area.kind == PavedKind::Garage;
    if tile.id.level < PAINT_FROM_LEVEL || !tile.areas.iter().any(is_garage) {
        return 0;
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let mut laid = 0;
    for mut stack in stacks(tile) {
        // Counter-clockwise, so that the garage is to the left of each side.
        let is_turned = signed_area_m2(&stack.corners) < 0.0;
        if is_turned {
            stack.corners.reverse();
        }
        let slabs = stack
            .slabs
            .iter()
            .filter_map(|slab| tile.buildings.get(*slab));
        let tops_m: Vec<f64> = slabs
            .map(|slab| f64::from(slab.base_m + slab.height_m))
            .collect();
        let Some(strip) = stack.strip(&tops_m) else {
            continue;
        };
        laid += 1;

        // The floors, with the strip cut out of each. What begins an outline goes on doing so,
        // for a building is known by it.
        let cut = strip.cut_out(&stack.corners, (0.0, 0.0));
        let mut outline = cut.clone();
        if is_turned {
            outline.reverse();
        }
        let outline: Vec<GeoPoint> = outline.iter().map(|at| point_at(&frame, *at)).collect();
        let bays = strip.cut_out(&stack.corners, NO_BAYS_M);
        // The sides of the strip that ramps begin and end at, by their numbers in the outline.
        let (low_end, high_end) = match strip.is_back {
            false => (strip.side + 1, strip.side + 3),
            true => (strip.side + 3, strip.side + 1),
        };
        for (floor, (slab, top_m)) in stack.slabs.iter().zip(&tops_m).enumerate() {
            if let Some(building) = tile.buildings.get_mut(*slab) {
                let first = building.footprint.first().copied();
                building.footprint.clone_from(&outline);
                if let (Some(corner), Some(first)) = (building.footprint.first_mut(), first) {
                    *corner = first;
                }
            }
            let is_top = floor + 1 == tops_m.len();
            let opens = [high_end, if is_top { high_end } else { low_end }];
            let height_m = *top_m as f32;
            tile.barriers.extend(walls(&frame, &cut, &opens, height_m));
            let corner = |at: &Plan| RoadPoint {
                point: point_at(&frame, *at),
                height_m,
            };
            tile.areas.push(PavedArea {
                kind: PavedKind::CarDeck,
                outline: bays.iter().map(corner).collect(),
            });
        }

        let (foot_m, head_m) = strip.climb_m();
        let on = |along_m: f64| strip.at(&stack.corners, along_m, STRIP_M * 0.5);
        let point = |along_m: f64, height_m: f64| RoadPoint {
            point: point_at(&frame, on(along_m)),
            height_m: height_m as f32,
        };
        let mut below_m = None;
        for top_m in &tops_m {
            let mut points = Vec::new();
            if below_m.is_none() {
                let way = (foot_m - head_m).signum();
                let steps = ((BEGINS_M.1 - BEGINS_M.0) / TRIED_M) as u32;
                let begins_m = (0..steps)
                    .map(|step| foot_m + way * (BEGINS_M.0 + f64::from(step) * TRIED_M))
                    .find(|along_m| !holds_point(&stack.corners, on(*along_m)))
                    .unwrap_or(foot_m + way * BEGINS_M.0);
                points.push(point(begins_m, stack.ground_at_m(on(begins_m))));
            }
            let from_m = below_m.unwrap_or_else(|| stack.ground_at_m(on(foot_m)));
            points.extend([point(foot_m, from_m), point(head_m, *top_m)]);
            let last = points.len() as u16 - 1;
            tile.roads.push(Road {
                points,
                width_m: LANE_M,
                kind: RoadKind::Service,
                bridges: vec![(last - 1, last)],
                ..Road::default()
            });
            below_m = Some(*top_m);
        }
    }
    laid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_park::tests::{metres, with_car_park};
    use crate::{
        Building, Purpose, Style, WayKind, bridges_mesh, buildings_mesh, deck_height_m, paved_areas,
    };

    /// A garage of 60 by 40 m with so many floors over the ground, on a gentle slope.
    fn garage(floors: u32) -> BuiltTile {
        let mut tile = with_car_park(PavedKind::Garage);
        let footprint: Vec<GeoPoint> = tile.areas[0].outline.iter().map(|c| c.point).collect();
        for floor in 0..floors {
            tile.buildings.push(Building {
                footprint: footprint.clone(),
                base_m: 16.6 + 3.1 * floor as f32,
                height_m: 0.95,
                roof: Roof::Deck,
                roof_height_m: if floor == 0 { 3.9 } else { 2.15 },
                wall_color: [186; 3],
                roof_color: [112; 3],
                purpose: Purpose::Other,
                style: Style::Plain,
                ground_m: Vec::new(),
                courts: Vec::new(),
                stilts: None,
            });
        }
        tile
    }

    #[test]
    fn a_ramp_leads_from_each_floor_to_the_next_with_no_step_between() {
        let mut tile = garage(4);
        let roads = tile.roads.len();
        assert_eq!(lay_car_ramps(&mut tile), 1);
        let ramps = &tile.roads[roads..];
        assert_eq!(ramps.len(), 4);
        for (floor, ramp) in ramps.iter().enumerate() {
            let head = ramp.points.last().unwrap();
            let top_m = 16.6 + 3.1 * floor as f32 + 0.95;
            assert!((head.height_m - top_m).abs() < 1e-3);
            let foot = ramp.points[ramp.points.len() - 2];
            let (a, b) = (metres(foot.point), metres(head.point));
            let climbs = f64::from(head.height_m - foot.height_m) / (b.0 - a.0).hypot(b.1 - a.1);
            assert!((0.05..CLIMBS_AT_MOST + 0.001).contains(&climbs), "{climbs}");
            if let Some(next) = ramps.get(floor + 1) {
                assert!((next.points[0].height_m - top_m).abs() < 1e-3);
            }
            // Nothing of a floor is over somebody on a ramp lower than they are high.
            let middle = GeoPoint::new(
                (foot.point.longitude_deg + head.point.longitude_deg) * 0.5,
                (foot.point.latitude_deg + head.point.latitude_deg) * 0.5,
            );
            let under_m = f64::from(foot.height_m + head.height_m) * 0.5 + 0.1;
            let deck_m = deck_height_m(&tile, middle, under_m).unwrap();
            assert!((deck_m - under_m + 0.1).abs() < 0.05, "{deck_m} {under_m}");
        }
        assert!(!bridges_mesh(&tile).is_empty());
        assert!(!buildings_mesh(&tile).is_empty());
    }

    #[test]
    fn every_floor_has_walls_but_where_a_ramp_begins_or_ends() {
        let mut tile = garage(3);
        let walls = tile.barriers.len();
        lay_car_ramps(&mut tile);
        let floors: Vec<usize> = [0, 1, 2]
            .map(|floor| {
                let top_m = 16.6 + 3.1 * floor as f32 + 0.95;
                let on_it = |wall: &&Barrier| (wall.points[0].height_m - top_m).abs() < 1e-3;
                tile.barriers[walls..].iter().filter(on_it).count()
            })
            .to_vec();
        // Four sides, one of them in two parts, and three of the strip.
        assert_eq!(floors, [6, 6, 7]);
    }

    #[test]
    fn cars_park_on_every_floor_and_nobody_in_the_way_to_a_ramp() {
        let mut tile = garage(3);
        let before = crate::car_park::tests::places(&tile).len();
        lay_car_ramps(&mut tile);
        let ramp = tile.roads.last().unwrap().points.clone();
        let places = crate::car_park::tests::places(&tile);
        assert!(places.len() > before * 2, "{} {before}", places.len());
        for floor in 0..3 {
            let top_m = 16.6 + 3.1 * floor as f32 + 0.95;
            let here = places.iter().filter(|it| (it.base_m - top_m).abs() < 0.02);
            assert!(here.clone().count() > 20, "{floor}");
            for place in here {
                let at = metres(place.point);
                for end in &ramp {
                    let end = metres(end.point);
                    assert!((at.0 - end.0).hypot(at.1 - end.1) > 4.0);
                }
            }
        }
    }

    #[test]
    fn the_bays_of_a_floor_are_painted_on_it_and_not_on_the_ground() {
        let mut tile = garage(2);
        let painted = |tile: &BuiltTile| crate::paint::streets_mesh(tile, &[]).triangle_count();
        let (was, on_the_ground) = (painted(&tile), paved_areas(&tile, WayKind::CarPark).len());
        lay_car_ramps(&mut tile);
        // A bay has a line to one side at least, in two triangles.
        assert!(painted(&tile) > was + 80);
        let now = paved_areas(&tile, WayKind::CarPark).len();
        assert!(
            now > on_the_ground / 2 && now < on_the_ground * 3 / 2,
            "{now} {on_the_ground}"
        );
    }

    #[test]
    fn no_pile_stands_where_cars_turn_round() {
        let mut tile = garage(2);
        let piles = |tile: &BuiltTile| {
            let floor = tile.buildings.last().unwrap();
            let corners: Vec<Plan> = floor.footprint.iter().map(|at| metres(*at)).collect();
            crate::sun_roof::piles_of(floor, &corners).unwrap().at
        };
        let was = piles(&tile).len();
        lay_car_ramps(&mut tile);
        let stand = piles(&tile);
        assert!(stand.len() > was / 2, "{} {was}", stand.len());
        for end in &tile.roads.last().unwrap().points {
            let end = metres(end.point);
            let near = |pile: &&Plan| length_2d(pile.0 - end.0, pile.1 - end.1) < 3.0;
            assert_eq!(stand.iter().filter(near).count(), 0);
        }
    }

    #[test]
    fn a_floor_keeps_its_first_corner_and_loses_only_the_strip() {
        let mut tile = garage(2);
        let was = tile.buildings.last().unwrap().clone();
        lay_car_ramps(&mut tile);
        let is = tile.buildings.last().unwrap();
        assert_eq!(was.number(), is.number());
        let area_m2 = |building: &Building| {
            let corners: Vec<Plan> = building.footprint.iter().map(|at| metres(*at)).collect();
            signed_area_m2(&corners).abs()
        };
        let lost_m2 = area_m2(&was) - area_m2(is);
        assert!((95.0..240.0).contains(&lost_m2), "{lost_m2}");
    }

    #[test]
    fn a_small_garage_stays_as_it_is() {
        let mut tile = garage(2);
        for building in &mut tile.buildings {
            for corner in &mut building.footprint {
                corner.longitude_deg = -118.4986 + (corner.longitude_deg + 118.4986) * 0.3;
            }
        }
        for corner in &mut tile.areas[0].outline {
            corner.point.longitude_deg = -118.4986 + (corner.point.longitude_deg + 118.4986) * 0.3;
        }
        for building in &mut tile.buildings {
            for corner in &mut building.footprint {
                corner.latitude_deg = 34.0086 + (corner.latitude_deg - 34.0086) * 0.3;
            }
        }
        for corner in &mut tile.areas[0].outline {
            corner.point.latitude_deg = 34.0086 + (corner.point.latitude_deg - 34.0086) * 0.3;
        }
        let small = tile.clone();
        assert_eq!(lay_car_ramps(&mut tile), 0);
        assert_eq!(small, tile);
    }
}
