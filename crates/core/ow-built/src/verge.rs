//! What grows between the kerb and the pavement of a street with houses, and round the trees
//! that stand in the pavement of a larger one.
//!
//! Each house looks after its own piece of the strip: most keep it as grass, some plant what
//! needs no water, and a few have it paved. The map says none of it, so it is drawn by where the
//! street is, and always the same.

use crate::mesh::{BuiltMesh, ROAD_LIFT_M, linear, variation};
use crate::paint::{
    InTheWay, KERB_M, KeepsOff, Laid, PARKING_M, PAVEMENT_COLOR, PAVEMENT_DROP_M, Plan, Strip,
    VERGE_M, lay_strip, pavement,
};
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};

/// How long the piece of one house is, about, in metres.
const LOT_M: f64 = 15.0;
/// Of a hundred pieces, how many are grass and how many are planted with what needs no water.
/// The others are paved.
const GRASS: f64 = 62.0;
const DRY: f64 = 28.0;
/// The colours of grass that is watered more and less, and of bark and of crushed stone.
const GRASSES: [[u8; 3]; 3] = [[84, 104, 56], [98, 116, 62], [118, 118, 72]];
const BARE: [[u8; 3]; 2] = [[108, 86, 66], [164, 146, 116]];
/// How long a stretch of one shade is, in metres, and how much the shades differ.
const SHADE_M: f64 = 5.0;
const UNEVEN: f64 = 0.09;
/// How far apart plants stand, how far from the middle of the strip at most, how high and how
/// wide the least and the greatest is, in metres, how many leaves one has and its colours.
const PLANTS_EVERY_M: f64 = 2.5;
const PLANT_ASIDE_M: f64 = 0.3;
const PLANT_M: [(f64, f64); 2] = [(0.25, 0.6), (0.4, 0.8)];
const LEAVES: usize = 4;
const LEAF_WIDE_M: f64 = 0.12;
const PLANTS: [[u8; 3]; 4] = [
    [112, 134, 116],
    [96, 116, 72],
    [138, 146, 120],
    [120, 96, 104],
];
/// Half the side of the square of earth round a tree in a pavement, in metres, how far over the
/// pavement it is drawn, and its colour.
const PIT_HALF_M: f64 = 0.62;
const PIT_OVER_M: f64 = 0.012;
const EARTH: [u8; 3] = [92, 76, 60];

/// What a piece of the strip between a kerb and a pavement is planted with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Planting {
    /// Grass that is mown.
    Grass,
    /// Bark or crushed stone, with plants that need little water.
    Dry,
    /// Nothing: it is paved.
    Paved,
}

/// How far from the edge of a road of a kind the strip that is planted begins and ends, in
/// metres. `None` for a road without one.
pub fn verge_beside_m(kind: RoadKind) -> Option<(f64, f64)> {
    (kind == RoadKind::Residential).then_some((PARKING_M + KERB_M, PARKING_M + KERB_M + VERGE_M))
}

/// How far from the edge of a road of a kind lamps, hydrants and what else stands on a pavement
/// stand, in metres: in the planted strip where there is one, or else `share` of the way across
/// the pavement. `None` for a road without a pavement.
pub(crate) fn stands_beside_m(kind: RoadKind, share: f64) -> Option<f64> {
    let (wide_m, begins_m) = pavement(kind)?;
    Some(match verge_beside_m(kind) {
        Some((from_m, to_m)) => (from_m + to_m) * 0.5,
        None => begins_m + wide_m * share,
    })
}

/// How many pieces the strip of a road so many metres long is in.
fn lots(length_m: f64) -> f64 {
    (length_m / LOT_M).round().max(1.0)
}

/// What a piece of the strip on one side of a road is like, by its number.
fn lot(road: &Road, number: f64, is_left: bool) -> (Planting, SeededRng) {
    let place = road
        .points
        .first()
        .map_or(0.0, |first| variation(first.point));
    let mut rng =
        SeededRng::new(u64::from(place.to_bits())).fork(number as u64 * 2 + u64::from(is_left));
    let draw = rng.range(0.0, 100.0);
    let planting = if draw < GRASS {
        Planting::Grass
    } else if draw < GRASS + DRY {
        Planting::Dry
    } else {
        Planting::Paved
    };
    (planting, rng)
}

/// What grows beside a road at a share of its length, 0 to 1, on its left or on its right. The
/// road is `length_m` metres long.
pub fn planting_at(road: &Road, length_m: f64, share: f64, is_left: bool) -> Planting {
    let lots = lots(length_m);
    let number = (share.clamp(0.0, 1.0) * lots).floor().min(lots - 1.0);
    lot(road, number, is_left).0
}

/// Lays the strip on both sides of a road. Where another street comes in it is paved.
pub(crate) fn add_verge(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    (own, road, laid): (usize, &Road, &Laid),
    way: &InTheWay,
) {
    let Some((from_m, to_m)) = verge_beside_m(road.kind) else {
        return;
    };
    let half_m = f64::from(road.width_m) * 0.5;
    let paved = Strip {
        slabs: true,
        keeps_off: KeepsOff::Parking,
        ..Strip::slab(
            half_m + from_m,
            half_m + to_m,
            PAVEMENT_DROP_M,
            PAVEMENT_COLOR,
        )
    };
    let planted = Strip {
        keeps_off: KeepsOff::Pavement,
        slabs: false,
        ..paved
    };
    let length_m = laid.length_m();
    let lots = lots(length_m);
    let lot_m = length_m / lots;
    for (is_left, paved, planted) in [
        (true, paved, planted),
        (false, paved.across(), planted.across()),
    ] {
        let grows = laid.clear_stretches(&planted, own, way);
        for (from_m, to_m) in laid.clear_stretches(&paved, own, way) {
            // What is between the planted stretches is paved.
            let mut done_m = from_m;
            for (a, b) in &grows {
                let (a, b) = (a.max(from_m), b.min(to_m));
                if a >= b {
                    continue;
                }
                if a > done_m {
                    lay_strip(mesh, world, up, &paved, laid, (done_m, a));
                }
                done_m = b;
                let mut number = (a / lot_m).floor();
                while number * lot_m < b && number < lots {
                    let piece = (a.max(number * lot_m), b.min((number + 1.0) * lot_m));
                    let (planting, mut rng) = lot(road, number, is_left);
                    number += 1.0;
                    if piece.1 <= piece.0 {
                        continue;
                    }
                    let color = match planting {
                        Planting::Paved => {
                            lay_strip(mesh, world, up, &paved, laid, piece);
                            continue;
                        }
                        Planting::Grass => GRASSES[rng.index(GRASSES.len())],
                        Planting::Dry => BARE[rng.index(BARE.len())],
                    };
                    let mut along_m = piece.0;
                    while along_m < piece.1 {
                        let shade = rng.range(1.0 - UNEVEN, 1.0 + UNEVEN);
                        let color = color.map(|channel| (f64::from(channel) * shade) as u8);
                        let next_m = (along_m + SHADE_M).min(piece.1);
                        let strip = Strip { color, ..planted };
                        lay_strip(mesh, world, up, &strip, laid, (along_m, next_m));
                        along_m = next_m;
                    }
                    if planting == Planting::Dry {
                        add_plants(mesh, world, up, (laid, &planted), piece, &mut rng);
                    }
                }
            }
            if to_m > done_m {
                lay_strip(mesh, world, up, &paved, laid, (done_m, to_m));
            }
        }
    }
}

/// Sets plants with stiff leaves along a piece of a strip.
fn add_plants(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    (laid, strip): (&Laid, &Strip),
    piece: (f64, f64),
    rng: &mut SeededRng,
) {
    let mut along_m = piece.0 + PLANTS_EVERY_M * 0.5;
    while along_m < piece.1 {
        let aside_m = rng.range(-PLANT_ASIDE_M, PLANT_ASIDE_M);
        let high_m = rng.range(PLANT_M[0].0, PLANT_M[0].1);
        let out_m = rng.range(PLANT_M[1].0, PLANT_M[1].1) * 0.5;
        let turn = rng.range(0.0, std::f64::consts::TAU);
        let color = linear(PLANTS[rng.index(PLANTS.len())], 1.0);
        let place = laid.beside(strip, along_m);
        along_m += PLANTS_EVERY_M;
        let Some((at, height_m)) = place else {
            continue;
        };
        let at = (at.0 + aside_m, at.1 + aside_m);
        let foot_m = height_m + ROAD_LIFT_M - PAVEMENT_DROP_M;
        for leaf in 0..LEAVES {
            let turn = turn + leaf as f64 / LEAVES as f64 * std::f64::consts::TAU;
            let (out, side) = ((turn.cos(), turn.sin()), (-turn.sin(), turn.cos()));
            // Every other leaf stands steeper.
            let (far_m, tip_m) = if leaf % 2 == 0 {
                (out_m, high_m * 0.7)
            } else {
                (out_m * 0.45, high_m)
            };
            let foot = |by_m: f64| (at.0 + side.0 * by_m, at.1 + side.1 * by_m);
            let tip = (at.0 + out.0 * far_m, at.1 + out.1 * far_m);
            let mut corner = |at: Plan, over_m: f64| {
                let vertex = mesh.vertex(world(at, foot_m + over_m), up, color)?;
                Some(vertex)
            };
            let corners = [
                corner(foot(-LEAF_WIDE_M), 0.0),
                corner(foot(LEAF_WIDE_M), 0.0),
                corner(tip, tip_m),
            ];
            let [a, b, c] = corners;
            // Seen from both sides.
            mesh.join([a, b, c]);
            mesh.join([a, c, b]);
        }
    }
}

/// Leaves a square of earth round every tree that stands in the pavement of a larger street.
pub(crate) fn add_pits(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    (tile, frame): (&BuiltTile, &LocalFrame),
    way: &InTheWay,
) {
    let color = linear(EARTH, 1.0);
    let local = |point: GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    for tree in &tile.trees {
        let at = local(tree.point);
        let Some((ends, heights_m)) = way.pavement_under(tile, at, PIT_HALF_M) else {
            continue;
        };
        let (east, north) = (ends.1.0 - ends.0.0, ends.1.1 - ends.0.1);
        let long_m = hypot(east, north).max(1e-6);
        let along = (east / long_m, north / long_m);
        let share_of = |at: Plan| {
            (((at.0 - ends.0.0) * along.0 + (at.1 - ends.0.1) * along.1) / long_m).clamp(0.0, 1.0)
        };
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(ahead, left)| {
            let (ahead, left) = (ahead * PIT_HALF_M, left * PIT_HALF_M);
            let at = (
                at.0 + along.0 * ahead - along.1 * left,
                at.1 + along.1 * ahead + along.0 * left,
            );
            let road_m = heights_m.0 + (heights_m.1 - heights_m.0) * share_of(at);
            let height_m = road_m + ROAD_LIFT_M - PAVEMENT_DROP_M + PIT_OVER_M;
            mesh.vertex(world(at, height_m), up, color)
        });
        let [a, b, c, d] = corners;
        mesh.join([a, b, c]);
        mesh.join([a, c, d]);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::TreeSpecies;
    use crate::lights::tests::street;
    use crate::streets_mesh;
    use crate::tile::{PavedArea, PavedKind, RoadPoint, Tree};

    /// Whether something is coloured as a plant beside a street.
    pub(crate) fn is_plant(color: [f32; 4]) -> bool {
        PLANTS.iter().any(|plant| linear(*plant, 1.0) == color)
    }

    /// How far east of the middle of a street of the tests, and how far north of it, the corners
    /// are of what has a colour that `is_meant`, in metres.
    fn corners(tile: &BuiltTile, is_meant: &dyn Fn([f32; 4]) -> bool) -> Vec<Plan> {
        let mesh = streets_mesh(tile, &[]);
        let colored = mesh.positions.iter().zip(&mesh.colors);
        colored
            .filter(|(_, color)| is_meant(**color))
            .map(|(at, _)| {
                let at = mesh.center + DVec3::new(at[0].into(), at[1].into(), at[2].into());
                let at = Geodetic::from_ecef(at);
                (
                    (at.longitude_rad.to_degrees() + 118.4986) * 92_300.0,
                    (at.latitude_rad.to_degrees() - 34.0086) * 110_900.0,
                )
            })
            .collect()
    }

    fn is_green(color: [f32; 4]) -> bool {
        let [red, green, blue, _] = color;
        !is_plant(color) && green >= red * 0.95 && green > blue * 1.8
    }

    #[test]
    fn a_street_with_houses_has_grass_and_dry_gardens_between_the_kerb_and_the_pavement() {
        let tile = street();
        let road = &tile.roads[0];
        let grass = corners(&tile, &is_green);
        assert!(grass.len() > 40, "{}", grass.len());
        let half_m = f64::from(road.width_m) * 0.5;
        let (from_m, to_m) = verge_beside_m(road.kind).unwrap();
        for (east_m, north_m) in &grass {
            let beside_m = north_m.abs() - half_m;
            assert!(
                (from_m - 0.05..to_m + 0.05).contains(&beside_m),
                "{beside_m}"
            );
            // One where two pieces meet belongs to either.
            let grows = |east_m: f64| {
                planting_at(road, 300.0, east_m / 300.0, *north_m > 0.0) == Planting::Grass
            };
            let is_on_grass = grows(east_m - 0.2) || grows(east_m + 0.2);
            assert!(is_on_grass, "{east_m} {north_m}");
        }
        assert!(!corners(&tile, &is_plant).is_empty());
        let mut service = tile.clone();
        service.roads[0].kind = RoadKind::Service;
        assert!(corners(&service, &is_green).is_empty());
    }

    #[test]
    fn a_street_that_comes_in_breaks_the_strip() {
        let mut tile = street();
        let mut side = tile.roads[0].clone();
        let at = |north_m: f64| RoadPoint {
            point: GeoPoint::new(-118.4986 + 150.0 / 92_300.0, 34.0086 + north_m / 110_900.0),
            height_m: 13.5,
        };
        side.points = vec![at(0.0), at(80.0)];
        tile.roads.push(side);
        let grass = corners(&tile, &is_green);
        let on_the_corner = |(east_m, north_m): &&Plan| {
            north_m.abs() < 8.5 && *north_m > 0.0 && (east_m - 150.0).abs() < 8.0
        };
        assert_eq!(grass.iter().filter(on_the_corner).count(), 0);
    }

    #[test]
    fn a_tree_in_the_pavement_of_a_larger_street_has_earth_round_it() {
        let mut tile = street();
        let tree = |north_m: f64| Tree {
            point: GeoPoint::new(-118.4986 + 40.0 / 92_300.0, 34.0086 + north_m / 110_900.0),
            base_m: 12.0,
            height_m: 6.0,
            crown_radius_m: 2.0,
            species: TreeSpecies::Broadleaf,
        };
        tile.trees = vec![tree(4.5 + 1.3), tree(20.0)];
        let earth = |tile: &BuiltTile| corners(tile, &|color| color == linear(EARTH, 1.0)).len();
        assert_eq!(earth(&tile), 0);
        tile.roads[0].kind = RoadKind::Major;
        assert_eq!(earth(&tile), 4);
    }

    #[test]
    fn a_median_has_no_pavement_beside_it() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        let paved = |tile: &BuiltTile| {
            let is_paved = |color| color == linear(PAVEMENT_COLOR, 1.0);
            let places = corners(tile, &is_paved);
            let count = |side: f64| places.iter().filter(|at| at.1 * side > 0.0).count();
            (count(1.0), count(-1.0))
        };
        let before = paved(&tile);
        let at = |east_m: f64, north_m: f64| RoadPoint {
            point: GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0),
            height_m: 12.0,
        };
        tile.areas.push(PavedArea {
            kind: PavedKind::Median,
            outline: vec![
                at(-5.0, 4.5),
                at(305.0, 4.5),
                at(305.0, 14.0),
                at(-5.0, 14.0),
            ],
        });
        let after = paved(&tile);
        assert_eq!(after.1, before.1);
        assert!(before.0 > 0 && after.0 == 0, "{before:?} {after:?}");
    }
}
