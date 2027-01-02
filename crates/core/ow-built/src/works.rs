//! Building sites: a few of a town's buildings stand unfinished.
//!
//! No map says which buildings are being built, so a small share of the
//! larger ones is chosen by where they stand. Everyone who reads a tile
//! chooses the same ones and makes the same thing of them: floors on
//! columns, as many as are up so far, a crane over the taller ones and a
//! hoarding around it all.

use crate::fittings::FittingKind;
use crate::lights::STREET_LIGHTS_FROM_LEVEL;
use crate::outdoors::OutdoorKind;
use crate::tile::{
    Barrier, BarrierKind, Building, BuiltTile, GeoPoint, METRES_PER_DEGREE, RoadKind, RoadPoint,
    Roof, SiteCrane, Standing,
};
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{SeededRng, hypot};

/// One in this many of the buildings that could be is a building site.
const ONE_IN: u64 = 12;
/// How high such a building is to be, least and most, in metres.
const HEIGHT_M: (f32, f32) = (9.0, 60.0);
/// How much ground it covers, least and most, in square metres.
const AREA_M2: (f64, f64) = (220.0, 2_600.0);
/// The most corners its outline has.
const CORNERS_AT_MOST: usize = 8;
/// From one floor to the next, in metres.
const STOREY_M: f32 = 3.4;
/// How thick a floor is, in metres.
const SLAB_M: f32 = 0.28;
/// How many trees are felled at most to make room for a site: a grove is left alone.
const TREES_FELLED_AT_MOST: usize = 3;
/// How far outside the walls the hoarding stands, in metres.
const HOARDING_OUT_M: f64 = 1.4;
/// How high the hoarding is, in metres.
pub(crate) const HOARDING_HIGH_M: f32 = 2.2;
/// How wide the gate in it is, in metres.
pub(crate) const GATE_M: f64 = 5.0;
/// How far from the edge of a street the hoarding keeps, in metres: room for
/// the pavement.
const PAVEMENT_M: f64 = 4.0;
/// Roads nearer than this say how the ground lies, in metres.
const GROUND_FROM_M: f64 = 60.0;
/// How far up or down those may be for the ground to count as level, in
/// metres.
const LEVEL_WITHIN_M: f64 = 1.5;
/// A building to be this high has a crane, in metres.
const CRANE_FROM_M: f32 = 11.0;
/// How far over the finished roof the arm of a crane is, in metres.
const CRANE_OVER_M: f32 = 9.0;
/// How wide its mast is, in metres.
const CRANE_WIDE_M: f64 = 1.5;
/// What lies on the highest floor for the crane to lift.
const ON_TOP: [OutdoorKind; 4] = [
    OutdoorKind::BrickStack,
    OutdoorKind::TimberStack,
    OutdoorKind::PipeStack,
    OutdoorKind::CementBags,
];
/// How near the mast that lies, in metres: the hook does not come closer.
const ON_TOP_FROM_M: f64 = 5.0;
/// Fresh concrete and a crane's paint, as sRGB red, green and blue.
pub(crate) const CONCRETE: [u8; 3] = [168, 166, 160];
const CRANE: [u8; 3] = [222, 176, 40];

/// What may lie on the lowest floor, and how many there are of it all, from and to.
const ON_THE_FLOOR: [OutdoorKind; 13] = [
    OutdoorKind::CementBags,
    OutdoorKind::BrickStack,
    OutdoorKind::TimberStack,
    OutdoorKind::CementMixer,
    OutdoorKind::PipeStack,
    OutdoorKind::SandHeap,
    OutdoorKind::MiniDigger,
    OutdoorKind::CageOfSteelBars,
    OutdoorKind::WallHalfBuilt,
    OutdoorKind::WelderAndBottles,
    OutdoorKind::GlassThatMeasures,
    OutdoorKind::DoorsAndWindowsWaiting,
    OutdoorKind::ShuttersForConcrete,
];
const ON_THE_FLOOR_COUNT: (f64, f64) = (4.0, 8.0);
/// What stands outside the hoarding, where there is room.
const OUTSIDE: [OutdoorKind; 15] = [
    OutdoorKind::SiteSign,
    OutdoorKind::PortableToilet,
    OutdoorKind::SiteCabin,
    OutdoorKind::WasteSkip,
    OutdoorKind::LightTower,
    OutdoorKind::WaterBarrier,
    OutdoorKind::ConePile,
    OutdoorKind::CrowdRail,
    OutdoorKind::TrafficDrum,
    OutdoorKind::RoadworksSign,
    OutdoorKind::DetourSign,
    OutdoorKind::PumpForConcrete,
    OutdoorKind::BoxThatHoldsATrench,
    OutdoorKind::BundlesOfPlanks,
    OutdoorKind::CubesOfLiquid,
];
/// How many places are tried for each thing.
const TRIES: usize = 24;
/// How far things are from one another, from the edge of the floor and from the hoarding, in
/// metres, and how long the way in through the gate is that is kept free.
const APART_M: f64 = 0.4;
const IN_FROM_EDGE_M: f64 = 0.5;
const FROM_HOARDING_M: f64 = 0.5;
const WAY_IN_M: f64 = 7.0;
/// How many scaffolds stand side by side along a wall at most, and how far their middle is from
/// it, in metres: between it and the hoarding.
const SCAFFOLDS_AT_MOST: usize = 5;
const SCAFFOLD_OUT_M: f64 = HOARDING_OUT_M * 0.5;

/// Metres east and north of a corner of the building, on ground taken as
/// flat.
pub(crate) struct Plan {
    origin: GeoPoint,
    metres_per_lon: f64,
}

impl Plan {
    pub(crate) fn at(origin: GeoPoint) -> Self {
        Self {
            origin,
            metres_per_lon: METRES_PER_DEGREE * origin.latitude_deg.to_radians().cos().max(0.01),
        }
    }

    pub(crate) fn metres(&self, point: GeoPoint) -> (f64, f64) {
        (
            (point.longitude_deg - self.origin.longitude_deg) * self.metres_per_lon,
            (point.latitude_deg - self.origin.latitude_deg) * METRES_PER_DEGREE,
        )
    }

    pub(crate) fn point(&self, (east, north): (f64, f64)) -> GeoPoint {
        GeoPoint::new(
            self.origin.longitude_deg + east / self.metres_per_lon,
            self.origin.latitude_deg + north / METRES_PER_DEGREE,
        )
    }
}

/// A number that depends on where something stands and on nothing else.
fn drawn_from(point: GeoPoint) -> u64 {
    // To a tenth of a metre, so that it does not hang on rounding.
    let steps = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
    let mut mixed = steps(point.longitude_deg)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(steps(point.latitude_deg));
    for _ in 0..2 {
        mixed = (mixed ^ (mixed >> 31)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    }
    mixed ^ (mixed >> 32)
}

pub(crate) fn distance_to_line(at: (f64, f64), from: (f64, f64), to: (f64, f64)) -> f64 {
    let (east, north) = (to.0 - from.0, to.1 - from.1);
    let long = east * east + north * north;
    let along = if long > 0.0 {
        (((at.0 - from.0) * east + (at.1 - from.1) * north) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    hypot(at.0 - from.0 - east * along, at.1 - from.1 - north * along)
}

/// An outline moved outwards. It must run counter-clockwise.
pub(crate) fn widened(corners: &[(f64, f64)], out_m: f64) -> Vec<(f64, f64)> {
    let count = corners.len();
    let corner = |index: usize| corners.get(index % count).copied().unwrap_or((0.0, 0.0));
    let outward = |a: (f64, f64), b: (f64, f64)| {
        let (east, north) = (b.0 - a.0, b.1 - a.1);
        let long = hypot(east, north).max(1e-6);
        (north / long, -east / long)
    };
    (0..count)
        .map(|index| {
            let (before, here, after) =
                (corner(index + count - 1), corner(index), corner(index + 1));
            let (a, b) = (outward(before, here), outward(here, after));
            // Along the line between the two, farther the sharper it is.
            let share = out_m / (1.0 + a.0 * b.0 + a.1 * b.1).max(0.3);
            (here.0 + (a.0 + b.0) * share, here.1 + (a.1 + b.1) * share)
        })
        .collect()
}

/// A line around the outline with a gate in the middle of its longest side.
fn with_a_gate(ring: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let count = ring.len();
    let corner = |index: usize| ring.get(index % count).copied().unwrap_or((0.0, 0.0));
    let long = |index: usize| {
        let (a, b) = (corner(index), corner(index + 1));
        hypot(b.0 - a.0, b.1 - a.1)
    };
    let side = (0..count)
        .max_by(|a, b| long(*a).total_cmp(&long(*b)))
        .unwrap_or(0);
    let (from, to) = (corner(side), corner(side + 1));
    let along = |metres: f64| {
        let share = 0.5 + metres / long(side).max(GATE_M * 2.0);
        (
            from.0 + (to.0 - from.0) * share,
            from.1 + (to.1 - from.1) * share,
        )
    };
    let mut line = vec![along(GATE_M / 2.0)];
    line.extend((1..=count).map(|on| corner(side + on)));
    line.push(along(-GATE_M / 2.0));
    line
}

/// What is needed to turn a building into a site.
struct Chosen {
    index: usize,
    plan: Plan,
    ring: Vec<(f64, f64)>,
    middle: (f64, f64),
    drawn: u64,
    /// The outline of the building, counter-clockwise.
    corners: Vec<(f64, f64)>,
}

/// Whether something that stands by a building goes away when work on it begins: bins, old
/// furniture and the like, but not what belongs to the street.
fn is_cleared_away(kind: FittingKind) -> bool {
    matches!(kind, FittingKind::Outdoor(kind) if kind != OutdoorKind::SchoolSign)
}

/// Fells the trees within the hoarding of a site, and takes away what stood by the building.
fn clear_ground(tile: &mut BuiltTile, site: &Chosen) {
    let holds = |point: GeoPoint| holds_point(&site.ring, site.plan.metres(point));
    tile.trees.retain(|tree| !holds(tree.point));
    tile.standing
        .retain(|thing| !is_cleared_away(thing.kind) || !holds(thing.point));
}

/// Whether a building of a tile is to be a site.
fn choose(tile: &BuiltTile, index: usize, one_in: u64) -> Option<Chosen> {
    let building = tile.buildings.get(index)?;
    let size = building.footprint.len();
    if building.roof != Roof::Flat
        || !building.courts.is_empty()
        || !(HEIGHT_M.0..=HEIGHT_M.1).contains(&building.height_m)
        || !(4..=CORNERS_AT_MOST).contains(&size)
    {
        return None;
    }
    let plan = Plan::at(*building.footprint.first()?);
    let mut corners: Vec<(f64, f64)> = building
        .footprint
        .iter()
        .map(|point| plan.metres(*point))
        .collect();
    let area = signed_area_m2(&corners);
    if !(AREA_M2.0..=AREA_M2.1).contains(&area.abs()) {
        return None;
    }
    if area < 0.0 {
        corners.reverse();
    }
    let sum = corners
        .iter()
        .fold((0.0, 0.0), |sum, c| (sum.0 + c.0, sum.1 + c.1));
    let middle = (sum.0 / size as f64, sum.1 / size as f64);
    let drawn = drawn_from(plan.point(middle));
    if !drawn.is_multiple_of(one_in) || !holds_point(&corners, middle) {
        return None;
    }

    // Nobody trades in it, lands on it or knows it by name.
    let number = u32::try_from(index).ok()?;
    let ring = widened(&corners, HOARDING_OUT_M);
    let holds = |point: GeoPoint| holds_point(&ring, plan.metres(point));
    if tile.places.iter().any(|place| place.building == number)
        || tile
            .standing
            .iter()
            .any(|thing| !is_cleared_away(thing.kind) && holds(thing.point))
        || tile.labels.iter().any(|label| holds(label.point))
        || tile.trees.iter().filter(|tree| holds(tree.point)).count() > TREES_FELLED_AT_MOST
    {
        return None;
    }
    // It stands by itself.
    let mut others = tile.buildings.iter().enumerate();
    if others.any(|(other, near)| {
        let first = near.footprint.first().map(|point| plan.metres(*point));
        let far = first.is_none_or(|at| hypot(at.0 - middle.0, at.1 - middle.1) > 300.0);
        other != index
            && !far
            && (near.footprint.iter().any(|point| holds(*point)) || {
                let outline: Vec<(f64, f64)> =
                    near.footprint.iter().map(|p| plan.metres(*p)).collect();
                ring.iter().any(|corner| holds_point(&outline, *corner))
            })
    }) {
        return None;
    }
    // Clear of every way, on ground as level as the streets around it say.
    let mut near_a_street = false;
    for road in &tile.roads {
        let keeps = f64::from(road.width_m) * 0.5
            + if matches!(road.kind, RoadKind::Path | RoadKind::Service) {
                0.3
            } else {
                PAVEMENT_M
            };
        for pair in road.points.windows(2) {
            let [a, b] = pair else { continue };
            let (from, to) = (plan.metres(a.point), plan.metres(b.point));
            let away = distance_to_line(middle, from, to);
            if away > 200.0 {
                continue;
            }
            let count = ring.len();
            let crosses = (0..count).any(|index| {
                let (Some(c), Some(d)) = (ring.get(index), ring.get((index + 1) % count)) else {
                    return false;
                };
                // Looked along every couple of metres of the hoarding.
                let steps = (hypot(d.0 - c.0, d.1 - c.1) / 2.0).ceil().max(1.0) as usize;
                (0..steps).any(|step| {
                    let share = step as f64 / steps as f64;
                    let at = (c.0 + (d.0 - c.0) * share, c.1 + (d.1 - c.1) * share);
                    distance_to_line(at, from, to) < keeps
                })
            });
            if crosses {
                return None;
            }
            if away < GROUND_FROM_M {
                near_a_street = true;
                let ground = f64::from(a.height_m.min(b.height_m));
                if (ground - f64::from(building.base_m)).abs() > LEVEL_WITHIN_M {
                    return None;
                }
            }
        }
    }
    near_a_street.then_some(Chosen {
        index,
        plan,
        ring,
        middle,
        drawn,
        corners,
    })
}

/// The ground something takes up: its middle, the compass direction it faces, and half its
/// length and depth, in metres.
#[derive(Clone, Copy)]
struct Stood {
    kind: OutdoorKind,
    at: (f64, f64),
    heading_rad: f64,
    half_m: (f64, f64),
}

impl Stood {
    fn new(kind: OutdoorKind, at: (f64, f64), heading_rad: f64) -> Self {
        let (long, deep, _) = kind.size_m();
        Self {
            kind,
            at,
            heading_rad,
            half_m: (long * 0.5, deep * 0.5),
        }
    }

    /// The corners and the middles of the sides of its ground, and so many metres round it.
    fn places(&self, more_m: f64) -> [(f64, f64); 8] {
        let (sin, cos) = self.heading_rad.sin_cos();
        let around = [
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 0.0),
        ];
        around.map(|(right, ahead)| {
            let right_m = right * (self.half_m.0 + more_m);
            let ahead_m = ahead * (self.half_m.1 + more_m);
            (
                self.at.0 + cos * right_m + sin * ahead_m,
                self.at.1 - sin * right_m + cos * ahead_m,
            )
        })
    }

    fn is_apart(&self, other: &Self) -> bool {
        let reach = |stood: &Self| hypot(stood.half_m.0, stood.half_m.1);
        hypot(self.at.0 - other.at.0, self.at.1 - other.at.1) > reach(self) + reach(other) + APART_M
    }
}

/// One side of an outline: where it begins, one metre along it and one out from it, and how
/// long it is, in metres.
type Side = ((f64, f64), (f64, f64), (f64, f64), f64);

/// The sides of an outline that runs counter-clockwise.
fn sides(ring: &[(f64, f64)]) -> impl Iterator<Item = Side> + '_ {
    let ends = ring.iter().zip(ring.iter().cycle().skip(1));
    ends.map(|(a, b)| {
        let long_m = hypot(b.0 - a.0, b.1 - a.1);
        let along = (
            (b.0 - a.0) / long_m.max(1e-6),
            (b.1 - a.1) / long_m.max(1e-6),
        );
        (*a, along, (along.1, -along.0), long_m)
    })
}

/// What lies and stands about a site: on its lowest floor, between the walls and the hoarding,
/// and outside that by the gate. The height is over the foot of the building, in metres.
fn stood_about(tile: &BuiltTile, site: &Chosen) -> Vec<(Stood, f32)> {
    let mut rng = SeededRng::new(site.drawn);
    let mut found: Vec<(Stood, f32)> = Vec::new();
    let longest = |sides: &mut dyn Iterator<Item = Side>| sides.max_by(|a, b| a.3.total_cmp(&b.3));
    let Some((from, along, out, long_m)) = longest(&mut sides(&site.ring)) else {
        return found;
    };
    let gate = (
        from.0 + along.0 * long_m * 0.5,
        from.1 + along.1 * long_m * 0.5,
    );
    let heading = |way: (f64, f64)| way.0.atan2(way.1);
    // Whether a place is on the way through the gate.
    let in_the_way = |at: (f64, f64)| {
        let off = (at.0 - gate.0, at.1 - gate.1);
        (off.0 * along.0 + off.1 * along.1).abs() < GATE_M * 0.5
            && (off.0 * out.0 + off.1 * out.1).abs() < WAY_IN_M
    };

    // Scaffolds side by side along another wall than that with the gate.
    let others = &mut sides(&site.corners).filter(|side| side.2.0 * out.0 + side.2.1 * out.1 < 0.9);
    if let Some((from, along, out, long_m)) = longest(others) {
        let wide_m = OutdoorKind::Scaffold.size_m().0;
        let count = ((long_m / wide_m) as usize).min(SCAFFOLDS_AT_MOST);
        let begins_m = (long_m - count as f64 * wide_m) * rng.next_f64();
        for number in 0..count {
            let along_m = begins_m + (number as f64 + 0.5) * wide_m;
            let at = (
                from.0 + along.0 * along_m + out.0 * SCAFFOLD_OUT_M,
                from.1 + along.1 * along_m + out.1 * SCAFFOLD_OUT_M,
            );
            found.push((Stood::new(OutdoorKind::Scaffold, at, heading(out)), 0.0));
        }
    }

    let begins = found.len();
    let (least, most) = ON_THE_FLOOR_COUNT;
    for _ in 0..rng.range(least, most) as usize {
        let kind = ON_THE_FLOOR[rng.index(ON_THE_FLOOR.len())];
        for _ in 0..TRIES {
            let (to, share) = (
                site.corners[rng.index(site.corners.len())],
                rng.next_f64().sqrt(),
            );
            let at = (
                site.middle.0 + (to.0 - site.middle.0) * share,
                site.middle.1 + (to.1 - site.middle.1) * share,
            );
            // In line with the walls one way or the other.
            let turned = rng.index(4) as f64 * std::f64::consts::FRAC_PI_2;
            let stood = Stood::new(kind, at, heading(out) + turned);
            let has_room = stood
                .places(IN_FROM_EDGE_M)
                .iter()
                .all(|at| holds_point(&site.corners, *at) && !in_the_way(*at))
                && found
                    .iter()
                    .skip(begins)
                    .all(|(other, _)| stood.is_apart(other));
            if has_room {
                found.push((stood, SLAB_M));
                break;
            }
        }
    }

    let begins = found.len();
    for kind in OUTSIDE {
        for _ in 0..TRIES {
            let all = sides(&site.ring).count();
            let Some((from, along, out, long_m)) = sides(&site.ring).nth(rng.index(all.max(1)))
            else {
                continue;
            };
            let along_m = rng.range(0.0, long_m);
            let out_m = FROM_HOARDING_M + kind.size_m().1 * 0.5;
            let at = (
                from.0 + along.0 * along_m + out.0 * out_m,
                from.1 + along.1 * along_m + out.1 * out_m,
            );
            let stood = Stood::new(kind, at, heading(out));
            let has_room = !stood.places(0.0).iter().any(|at| in_the_way(*at))
                && found
                    .iter()
                    .skip(begins)
                    .all(|(other, _)| stood.is_apart(other))
                && is_open_ground(tile, site, &stood);
            if has_room {
                found.push((stood, 0.0));
                break;
            }
        }
    }
    found
}

/// What lies on the highest floor of a site with a crane, in line with its arm or across it.
fn loads_on_top(site: &Chosen, turned: f64) -> Vec<Stood> {
    let mut rng = SeededRng::new(site.drawn ^ 1);
    let mut found: Vec<Stood> = Vec::new();
    for kind in ON_TOP {
        for _ in 0..TRIES {
            let to = site.corners[rng.index(site.corners.len())];
            let share = rng.next_f64().sqrt();
            let off = (
                (to.0 - site.middle.0) * share,
                (to.1 - site.middle.1) * share,
            );
            let at = (site.middle.0 + off.0, site.middle.1 + off.1);
            let across = rng.index(2) as f64 * std::f64::consts::FRAC_PI_2;
            let stood = Stood::new(kind, at, turned + across);
            let is_held = (stood.places(IN_FROM_EDGE_M).iter())
                .all(|place| holds_point(&site.corners, *place));
            if is_held
                && hypot(off.0, off.1) > ON_TOP_FROM_M
                && found.iter().all(|other| stood.is_apart(other))
            {
                found.push(stood);
                break;
            }
        }
    }
    found
}

/// Whether nothing is where something would stand outside a hoarding: no street with its
/// pavement, no other building, no tree and nothing the map knows of.
fn is_open_ground(tile: &BuiltTile, site: &Chosen, stood: &Stood) -> bool {
    let places = stood.places(APART_M);
    let reach_m = hypot(stood.half_m.0, stood.half_m.1);
    let clear_of = |point: GeoPoint, room_m: f64| {
        let at = site.plan.metres(point);
        hypot(at.0 - stood.at.0, at.1 - stood.at.1) > reach_m + room_m
    };
    places.iter().all(|at| !holds_point(&site.ring, *at))
        && tile.trees.iter().all(|tree| clear_of(tree.point, APART_M))
        && (tile.standing.iter()).all(|thing| {
            let (long, deep, _) = thing.kind.size_m();
            clear_of(thing.point, long.max(deep) * 0.5)
        })
        && tile.buildings.iter().enumerate().all(|(index, near)| {
            let is_far = (near.footprint.first()).is_none_or(|first| clear_of(*first, 300.0));
            index == site.index || is_far || {
                let outline: Vec<(f64, f64)> = near
                    .footprint
                    .iter()
                    .map(|p| site.plan.metres(*p))
                    .collect();
                !places.iter().any(|at| holds_point(&outline, *at))
            }
        })
        && tile.roads.iter().all(|road| {
            let keeps_m = f64::from(road.width_m) * 0.5
                + if matches!(road.kind, RoadKind::Path | RoadKind::Service) {
                    0.3
                } else {
                    PAVEMENT_M
                };
            road.points.windows(2).all(|pair| {
                let [a, b] = pair else { return true };
                let (from, to) = (site.plan.metres(a.point), site.plan.metres(b.point));
                let near_m = distance_to_line(stood.at, from, to);
                near_m > keeps_m + reach_m
                    || places
                        .iter()
                        .all(|at| distance_to_line(*at, from, to) > keeps_m)
            })
        })
}

/// A box with nothing drawn on it: `wide` metres about a line from one place
/// to another, `high` metres up from `base_m`.
fn beam(
    plan: &Plan,
    (from, to): ((f64, f64), (f64, f64)),
    wide: f64,
    (base_m, high): (f32, f32),
) -> Building {
    let (east, north) = (to.0 - from.0, to.1 - from.1);
    let long = hypot(east, north).max(1e-6);
    let (aside_east, aside_north) = (-north / long * wide * 0.5, east / long * wide * 0.5);
    let corner = |at: (f64, f64), side: f64| {
        plan.point((at.0 + aside_east * side, at.1 + aside_north * side))
    };
    Building {
        footprint: vec![
            corner(from, -1.0),
            corner(to, -1.0),
            corner(to, 1.0),
            corner(from, 1.0),
        ],
        base_m,
        height_m: high,
        roof: Roof::Deck,
        roof_height_m: 0.0,
        wall_color: CRANE,
        roof_color: CRANE,
        purpose: crate::Purpose::Other,
        style: crate::Style::Plain,
        ground_m: Vec::new(),
        courts: Vec::new(),
        stilts: None,
    }
}

/// Makes building sites of a few of the buildings in a tile, the same ones
/// whoever reads it. Coarser tiles do not say which are in use, so in those
/// every building is whole. A site keeps its building's place in the list, as its
/// lowest floor, and the rest of it is added at the end. Returns how many
/// there are.
pub fn begin_sites(tile: &mut BuiltTile) -> usize {
    begin_sites_of(tile, ONE_IN)
}

/// The cranes of a tile whose masts still stand, when blocks have been cleared or changed since
/// its building sites were begun.
pub fn standing_cranes(tile: &BuiltTile) -> Vec<SiteCrane> {
    let is_held = |crane: &SiteCrane| {
        let plan = Plan::at(crane.point);
        tile.buildings.iter().any(|building| {
            building.footprint.len() == 4
                && (building.base_m + building.height_m - crane.base_m - crane.jib_m).abs() < 0.1
                && {
                    let outline: Vec<(f64, f64)> =
                        (building.footprint.iter().map(|point| plan.metres(*point))).collect();
                    holds_point(&outline, (0.0, 0.0))
                }
        })
    };
    tile.cranes
        .iter()
        .filter(|it| is_held(it))
        .copied()
        .collect()
}

fn begin_sites_of(tile: &mut BuiltTile, one_in: u64) -> usize {
    if tile.id.level < STREET_LIGHTS_FROM_LEVEL {
        return 0;
    }
    let chosen: Vec<Chosen> = (0..tile.buildings.len())
        .filter_map(|index| choose(tile, index, one_in))
        .collect();
    for site in &chosen {
        clear_ground(tile, site);
    }
    let about: Vec<Vec<(Stood, f32)>> = chosen.iter().map(|site| stood_about(tile, site)).collect();
    for (site, about) in chosen.iter().zip(about) {
        let Some(building) = tile.buildings.get_mut(site.index) else {
            continue;
        };
        let (base_m, height_m) = (building.base_m, building.height_m);
        tile.standing
            .extend(about.into_iter().map(|(stood, up_m)| Standing {
                kind: FittingKind::Outdoor(stood.kind),
                point: site.plan.point(stood.at),
                base_m: base_m + up_m,
                heading_rad: Some(stood.heading_rad),
            }));
        let storeys = (height_m / STOREY_M).round().max(2.0) as u64;
        // Two floors at least, and never quite all.
        let up = 2 + (site.drawn >> 20) % (storeys - 1).max(1);
        building.roof = Roof::Deck;
        building.height_m = SLAB_M;
        building.roof_height_m = 0.0;
        (building.wall_color, building.roof_color) = (CONCRETE, CONCRETE);
        let floor = building.clone();
        for storey in 1..up {
            tile.buildings.push(Building {
                base_m: base_m + storey as f32 * STOREY_M,
                // The columns stand on the floor below.
                roof_height_m: STOREY_M - SLAB_M,
                ..floor.clone()
            });
        }
        if height_m >= CRANE_FROM_M {
            let mast = CRANE_WIDE_M;
            let top_m = base_m + height_m + CRANE_OVER_M;
            let turned = ((site.drawn >> 40) as f64 % 360.0).to_radians();
            let (sin, cos) = turned.sin_cos();
            let on = |metres: f64| (site.middle.0 + sin * metres, site.middle.1 + cos * metres);
            let foot = (on(-mast / 2.0), on(mast / 2.0));
            tile.buildings
                .push(beam(&site.plan, foot, mast, (base_m, top_m - base_m)));
            tile.cranes.push(SiteCrane {
                point: site.plan.point(site.middle),
                base_m,
                jib_m: top_m - base_m,
                heading_rad: turned,
            });
            let deck_m = (up - 1) as f32 * STOREY_M + SLAB_M;
            let loads = loads_on_top(site, turned);
            tile.standing
                .extend(loads.into_iter().map(|stood| Standing {
                    kind: FittingKind::Outdoor(stood.kind),
                    point: site.plan.point(stood.at),
                    base_m: base_m + deck_m,
                    heading_rad: Some(stood.heading_rad),
                }));
        }
        tile.barriers.push(Barrier {
            kind: BarrierKind::Fence,
            points: with_a_gate(&site.ring)
                .into_iter()
                .map(|at| RoadPoint {
                    point: site.plan.point(at),
                    height_m: base_m,
                })
                .collect(),
            height_m: HOARDING_HIGH_M,
        });
    }
    chosen.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::{Place, Road};

    /// A block 20 by 30 metres beside a street.
    fn town() -> BuiltTile {
        let origin = GeoPoint::new(-118.49, 34.01);
        let plan = Plan::at(origin);
        let at = |east: f64, north: f64| plan.point((east, north));
        let id = ow_geo::TileId::containing(15, 34.01_f64.to_radians(), (-118.49_f64).to_radians());
        let mut tile = BuiltTile::empty(id);
        tile.buildings.push(Building {
            footprint: vec![at(0.0, 0.0), at(0.0, 30.0), at(20.0, 30.0), at(20.0, 0.0)],
            base_m: 20.0,
            height_m: 17.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 190, 180],
            roof_color: [120, 120, 120],
            purpose: crate::Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        });
        let on = |east: f64| RoadPoint {
            point: at(east, -14.0),
            height_m: 20.2,
        };
        tile.roads.push(Road {
            points: vec![on(-50.0), on(80.0)],
            width_m: 12.0,
            kind: RoadKind::Minor,
            ..Road::default()
        });
        tile
    }

    #[test]
    fn a_site_has_floors_a_crane_and_a_hoarding_with_a_gate() {
        let mut tile = town();
        assert_eq!(begin_sites_of(&mut tile, 1), 1);
        assert!(tile.buildings.iter().all(|part| part.roof == Roof::Deck));
        // The lowest floor is where the building was, and a mast comes last with its arm on top.
        assert_eq!(
            (tile.buildings[0].base_m, tile.buildings[0].height_m),
            (20.0, SLAB_M)
        );
        let floors = tile.buildings.len() - 1;
        assert!((2..=5).contains(&floors), "{floors}");
        assert!((tile.buildings[1].base_m - 20.0 - STOREY_M).abs() < 1e-4);
        assert_eq!(standing_cranes(&tile), tile.cranes);
        let (mast, arm) = (&tile.buildings[floors], &tile.cranes[0]);
        assert!((arm.base_m + arm.jib_m - 46.0).abs() < 1e-3);
        assert!((mast.base_m + mast.height_m - 46.0).abs() < 1e-3);
        let fence = &tile.barriers[0];
        let plan = Plan::at(GeoPoint::new(-118.49, 34.01));
        let line: Vec<(f64, f64)> = fence.points.iter().map(|p| plan.metres(p.point)).collect();
        let (first, last) = (line[0], line[line.len() - 1]);
        assert!(((first.0 - last.0).hypot(first.1 - last.1) - GATE_M).abs() < 0.01);
        let low = line.iter().map(|at| at.0).fold(f64::INFINITY, f64::min);
        assert!((low + HOARDING_OUT_M).abs() < 0.01, "{line:?}");
        // And it is made the same way by everyone.
        let mut again = town();
        begin_sites_of(&mut again, 1);
        assert_eq!(again, tile);
    }

    #[test]
    fn a_site_has_scaffolds_at_its_wall_and_things_on_its_floor_and_outside() {
        let mut tile = town();
        begin_sites_of(&mut tile, 1);
        let plan = Plan::at(GeoPoint::new(-118.49, 34.01));
        let (mut at_wall, mut on_floor, mut outside, mut on_deck) = (0, 0, 0, 0);
        let floors = tile.buildings.len() - 1;
        for thing in &tile.standing {
            let FittingKind::Outdoor(kind) = thing.kind else {
                unreachable!("{thing:?}");
            };
            let (east, north) = plan.metres(thing.point);
            let in_m = east.min(20.0 - east).min(north).min(30.0 - north);
            if kind == OutdoorKind::Scaffold {
                at_wall += 1;
                assert!((in_m + SCAFFOLD_OUT_M).abs() < 0.01, "{thing:?}");
            } else if in_m > 0.0 {
                on_floor += 1;
                assert!(in_m > kind.size_m().1 * 0.5, "{thing:?}");
                // On the lowest floor, or on the highest for the crane.
                let up_m = thing.base_m - 20.0 - SLAB_M;
                let on_top = (up_m / STOREY_M - (floors - 1) as f32).abs() < 1e-3;
                assert!(up_m.abs() < 1e-4 || on_top && ON_TOP.contains(&kind));
                on_deck += usize::from(on_top);
            } else {
                outside += 1;
                assert!(in_m < -HOARDING_OUT_M, "{thing:?}");
                assert!(north > -4.5, "on the pavement: {thing:?}");
            }
        }
        assert!(
            at_wall >= 3 && on_floor >= 3 && outside >= 3 && on_deck >= 2,
            "{at_wall} {on_floor} {outside} {on_deck}"
        );
    }

    #[test]
    fn trees_and_bins_make_room_for_a_site_but_a_grove_does_not() {
        let plan = Plan::at(GeoPoint::new(-118.49, 34.01));
        let tree = |east: f64| crate::Tree {
            point: plan.point((east, 5.0)),
            base_m: 20.0,
            height_m: 6.0,
            crown_radius_m: 2.0,
            species: crate::TreeSpecies::ALL[0],
        };
        let bins = |east: f64| Standing {
            kind: FittingKind::Outdoor(OutdoorKind::WheeledBins),
            point: plan.point((east, 5.0)),
            base_m: 20.0,
            heading_rad: Some(0.0),
        };
        // One of each on the ground of the site, and one of each well beside it.
        let mut tile = town();
        tile.trees = vec![tree(-0.5), tree(-9.0)];
        tile.standing = vec![bins(-0.5), bins(-9.0)];
        assert_eq!(begin_sites_of(&mut tile, 1), 1);
        assert_eq!(tile.trees, vec![tree(-9.0)]);
        assert!(!tile.standing.contains(&bins(-0.5)));
        assert!(tile.standing.contains(&bins(-9.0)));

        let mut grove = town();
        grove.trees = (0..=TREES_FELLED_AT_MOST).map(|n| tree(n as f64)).collect();
        assert_eq!(begin_sites_of(&mut grove, 1), 0);
    }

    #[test]
    fn what_is_in_use_or_in_the_way_is_left_alone() {
        let left = |change: &dyn Fn(&mut BuiltTile)| {
            let mut tile = town();
            change(&mut tile);
            let before = tile.clone();
            begin_sites_of(&mut tile, 1) == 0 && tile == before
        };
        assert!(!left(&|_| ()));
        assert!(left(&|tile| tile.buildings[0].height_m = 5.0));
        assert!(left(&|tile| tile.buildings[0].roof = Roof::Gabled));
        assert!(left(&|tile| tile.places.push(Place {
            building: 0,
            edge: 0,
            along: 0.5,
            floor_m: 20.0,
            kind: 0,
            seed: 1,
            letting: Default::default(),
        })));
        // The street comes too near, the ground falls away, or there is no
        // street at all.
        assert!(left(&|tile| tile.roads[0].width_m = 24.0));
        assert!(left(&|tile| {
            for point in &mut tile.roads[0].points {
                point.height_m = 12.0;
            }
        }));
        assert!(left(&|tile| tile.roads.clear()));
        // Another building joins on to it.
        assert!(left(&|tile| {
            let mut next = tile.buildings[0].clone();
            next.height_m = 5.0;
            tile.buildings.push(next);
        }));
    }
}
