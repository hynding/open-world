//! What stands out before shops and in streets for people on foot: the tables of cafes
//! under their parasols, and boxes with flowers.

use crate::fittings::{Fitting, FittingKind, nearest};
use crate::lights::{Clear, ON_FOOT_LIGHTS_M, ON_FOOT_OUT_M};
use crate::mesh::{BuiltMesh, ROAD_LIFT_M, Site, linear, ring};
use crate::paint::{PAINT_FROM_LEVEL, PAVEMENT_DROP_M, Plan, is_street_on_foot};
use crate::shopfront::{AWNING_M, Awning, each_front};
use crate::street_room::StreetRoom;
use crate::tile::{BuiltTile, GeoPoint, Place, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};
use std::f64::consts::PI;

/// The number of the first table and of the first box of flowers in a tile, more than there
/// are things along the streets that the map knows of.
const FIRST_TABLE: u32 = 3 << 20;
const FIRST_PLANTER: u32 = 7 << 19;
/// How far before the wall the middle of a table is, in metres: its parasol is clear of the
/// awning.
const TABLE_OUT_M: f64 = AWNING_M.2 + CANOPY_M.2 + 0.1;
/// How far from the middle of the door the nearest table is, and how far it is from there
/// to the next, in metres.
const FROM_DOOR_M: f64 = 2.35;
const TABLES_APART_M: f64 = 2.9;
/// The most tables to each side of a door.
const TABLES_A_SIDE: u32 = 2;
/// How far past the end of a shop's own front its tables go, in metres.
const PAST_FRONT_M: f64 = 0.8;
/// The least room between a table and the kerb for people to walk past, in metres, and
/// between it and a tree or anything else that stands there.
const LEAVES_M: f64 = 2.3;
const CLEAR_OF_OTHERS_M: f64 = 1.7;
/// How far from a table the street or path may be whose height is its own, in metres.
const HEIGHT_WITHIN_M: f64 = 14.0;
/// How far the ground at a table may be over or under the floor of its shop, in metres.
pub(crate) const LEVEL_WITHIN_M: f64 = 0.6;
/// How far from the middle of a table the middle of a chair is, in metres.
pub const CHAIR_OUT_M: f64 = 0.66;
/// How high over the ground the edge of a parasol and its top are, and how wide it is from
/// the middle, in metres.
pub(crate) const CANOPY_M: (f64, f64, f64) = (2.12, 2.55, 1.15);
/// How far over a street's height its pavement is drawn, in metres.
const PAVED_OVER_M: f32 = (ROAD_LIFT_M - PAVEMENT_DROP_M) as f32;
/// The sides of a parasol and of a plant.
const SIDES: usize = 8;
/// The cloths of parasols, as sRGB.
const CLOTHS: [[u8; 3]; 6] = [
    [226, 220, 204],
    [168, 52, 44],
    [40, 92, 74],
    [44, 78, 128],
    [208, 162, 70],
    [214, 206, 188],
];
/// The leaves in a box and the flowers over them, as sRGB.
const LEAVES: [u8; 3] = [66, 104, 48];
const FLOWERS: [[u8; 3]; 5] = [
    [198, 52, 84],
    [222, 150, 44],
    [168, 92, 176],
    [232, 224, 214],
    [206, 74, 40],
];
/// Where along a box its plants are, how high they go and how wide they are, in metres.
const PLANTS_M: [(f64, f64, f64); 4] = [
    (-0.56, 0.84, 0.26),
    (-0.18, 0.96, 0.29),
    (0.2, 0.88, 0.27),
    (0.57, 0.93, 0.27),
];
/// How high the earth in a box is, in metres.
const EARTH_M: f64 = 0.5;

/// The plan of a tile, in metres east and north of its middle.
pub(crate) struct TilePlan {
    frame: LocalFrame,
}

impl TilePlan {
    pub(crate) fn of(tile: &BuiltTile) -> Self {
        let frame = LocalFrame::at(tile.id.bounds().center());
        Self { frame }
    }

    pub(crate) fn local(&self, point: GeoPoint) -> Plan {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = self.frame.to_local(at.to_ecef());
        (at.x, -at.z)
    }

    fn point(&self, at: Plan) -> GeoPoint {
        let foot = Geodetic::from_ecef(self.frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        GeoPoint::new(
            foot.longitude_rad.to_degrees(),
            foot.latitude_rad.to_degrees(),
        )
    }
}

/// The tables before the shops of a tile that `serve` at them, by the numbers tiles store
/// for their kinds, and the boxes of flowers in its streets for people on foot. They keep
/// clear of the `others` that stand there. A tile coarser than level 15 has none.
pub fn street_tables(
    tile: &BuiltTile,
    others: &[Fitting],
    serve: &dyn Fn(u8) -> bool,
) -> Vec<Fitting> {
    street_tables_in(tile, others, serve, &StreetRoom::default())
}

/// The [`street_tables`] of a tile, with what is known of its streets.
pub fn street_tables_in(
    tile: &BuiltTile,
    others: &[Fitting],
    serve: &dyn Fn(u8) -> bool,
    room: &StreetRoom,
) -> Vec<Fitting> {
    let has_shop = tile.places.iter().any(|place| serve(place.kind));
    let has_street = tile.roads.iter().any(is_street_on_foot);
    if tile.id.level < PAINT_FROM_LEVEL || !(has_shop || has_street) {
        return Vec::new();
    }
    let plan = TilePlan::of(tile);
    let local = |point| plan.local(point);
    let clear = room.clear(tile);
    let mut taken: Vec<Plan> = others.iter().map(|other| local(other.point)).collect();
    taken.extend(
        crate::lights::street_lights_in(tile, room)
            .iter()
            .map(|light| local(light.point)),
    );
    let doors: Vec<Plan> = door_places(tile, &plan);
    let mut found = Vec::new();
    if has_shop {
        each_front(tile, &|_| 0, |building, site, places, fronts| {
            for (index, layout) in fronts {
                let Some(place) = places
                    .get(*index)
                    .filter(|place| serve(place.kind) && place.letting.stage.trades())
                else {
                    continue;
                };
                let front = layout.front(site);
                let reach_m = layout.reach_m();
                let heading_rad = front.out.0.atan2(front.out.1);
                let place_number = building.wrapping_mul(4) + *index as u32;
                let sides = [(-1.0, reach_m[0]), (1.0, reach_m[1])];
                for (side, (way, reach_m)) in (0..).zip(sides) {
                    for nth in 0..TABLES_A_SIDE {
                        let along_m = FROM_DOOR_M + TABLES_APART_M * f64::from(nth);
                        if along_m > reach_m + PAST_FRONT_M {
                            break;
                        }
                        let at = Geodetic::from_ecef(front.at(way * along_m, 0.0, TABLE_OUT_M));
                        let point = GeoPoint::new(
                            at.longitude_rad.to_degrees(),
                            at.latitude_rad.to_degrees(),
                        );
                        let at = local(point);
                        let alone = |others: &[Plan], room_m: f64| {
                            let far = |o: &Plan| hypot(o.0 - at.0, o.1 - at.1) > room_m;
                            others.iter().all(far)
                        };
                        if !clear.with_room(at, None, LEAVES_M, CLEAR_OF_OTHERS_M)
                            || !alone(&taken, CLEAR_OF_OTHERS_M)
                            || !alone(&doors, CLEAR_OF_OTHERS_M)
                        {
                            continue;
                        }
                        let base_m = at_the_wall_m(tile, place).or_else(|| {
                            let near = nearest(tile, point, &local, HEIGHT_WITHIN_M, |kind| {
                                !matches!(kind, RoadKind::Rail | RoadKind::Runway)
                            })?;
                            Some(near.edge_m() + PAVED_OVER_M)
                        });
                        let Some(base_m) = base_m else { continue };
                        if f64::from(place.floor_m - base_m).abs() > LEVEL_WITHIN_M {
                            continue;
                        }
                        taken.push(at);
                        let of_shop = side * TABLES_A_SIDE + nth;
                        found.push(Fitting {
                            number: FIRST_TABLE + place_number % (1 << 17) * 4 + of_shop,
                            kind: FittingKind::CafeTable,
                            point,
                            base_m,
                            heading_rad,
                        });
                    }
                }
            }
        });
    }
    planters(tile, &plan, clear, &mut taken, &mut found);
    found
}

/// How high the ground is by the wall at the door of a place, in metres above the ellipsoid,
/// where the tile says.
pub(crate) fn at_the_wall_m(tile: &BuiltTile, place: &Place) -> Option<f32> {
    let building = tile.buildings.get(place.building as usize)?;
    let corner = usize::from(place.edge);
    let from = building.ground_m.get(corner)?;
    let next = (corner + 1) % building.footprint.len().max(1);
    let to = building.ground_m.get(next)?;
    Some(building.base_m + from + (to - from) * place.along.clamp(0.0, 1.0))
}

/// Where the doors of a tile's shops are.
pub(crate) fn door_places(tile: &BuiltTile, plan: &TilePlan) -> Vec<Plan> {
    let mut doors = Vec::new();
    each_front(tile, &|_| 0, |_, site, _, fronts| {
        for (_, layout) in fronts {
            let at = Geodetic::from_ecef(layout.front(site).at(0.0, 0.0, TABLE_OUT_M * 0.5));
            doors.push(plan.local(GeoPoint::new(
                at.longitude_rad.to_degrees(),
                at.latitude_rad.to_degrees(),
            )));
        }
    });
    doors
}

/// Adds the boxes of flowers in the streets for people on foot, each across from a light.
fn planters(
    tile: &BuiltTile,
    plan: &TilePlan,
    clear: &Clear,
    taken: &mut Vec<Plan>,
    found: &mut Vec<Fitting>,
) {
    let mut number = FIRST_PLANTER;
    let every_m = ON_FOOT_LIGHTS_M.0;
    for road in tile.roads.iter().filter(|road| is_street_on_foot(road)) {
        let mut to_next_m = every_m * 0.5;
        // The lights begin on the right.
        let mut left = true;
        for (stretch, pair) in road.points.windows(2).enumerate() {
            let [from, to] = pair else { continue };
            let (a, b) = (plan.local(from.point), plan.local(to.point));
            let long_m = hypot(b.0 - a.0, b.1 - a.1);
            if long_m <= 0.0 {
                continue;
            }
            let way = ((b.0 - a.0) / long_m, (b.1 - a.1) / long_m);
            while to_next_m <= long_m {
                let out_m = if left { ON_FOOT_OUT_M } else { -ON_FOOT_OUT_M };
                let at = (
                    a.0 + way.0 * to_next_m - way.1 * out_m,
                    a.1 + way.1 * to_next_m + way.0 * out_m,
                );
                let share = to_next_m / long_m;
                let height_m = road.surface_m(stretch, share, out_m) as f32;
                let far = |o: &Plan| hypot(o.0 - at.0, o.1 - at.1) > CLEAR_OF_OTHERS_M;
                if clear.with_room(at, None, LEAVES_M, CLEAR_OF_OTHERS_M) && taken.iter().all(far) {
                    taken.push(at);
                    let toward = (way.1 * out_m, -way.0 * out_m);
                    found.push(Fitting {
                        number,
                        kind: FittingKind::Planter,
                        point: plan.point(at),
                        base_m: height_m + PAVED_OVER_M,
                        heading_rad: toward.0.atan2(toward.1),
                    });
                }
                number += 1;
                left = !left;
                to_next_m += every_m;
            }
            to_next_m -= long_m;
        }
    }
}

/// Joins two rings, the lower first, seen from outside.
fn join(mesh: &mut BuiltMesh, low: &[Option<u32>; SIDES], high: &[Option<u32>; SIDES]) {
    let pick = |ring: &[Option<u32>; SIDES], at: usize| ring.get(at).copied().flatten();
    for side in 0..SIDES {
        let next = (side + 1) % SIDES;
        mesh.join([pick(low, side), pick(low, next), pick(high, next)]);
        mesh.join([pick(low, side), pick(high, next), pick(high, side)]);
    }
}

/// The colour of the parasol over the table with a number, as sRGB: all tables of a shop have
/// the same.
pub(crate) fn cloth_of(number: u32) -> [u8; 3] {
    let shop = u64::from((number - FIRST_TABLE.min(number)) / 4);
    let cloth = SeededRng::new(shop).index(CLOTHS.len());
    CLOTHS.get(cloth).copied().unwrap_or([226, 220, 204])
}

/// The colour of the flowers in the box with a number, as sRGB.
pub(crate) fn flowers_of(number: u32) -> [u8; 3] {
    let kind = SeededRng::new(u64::from(number)).index(FLOWERS.len());
    FLOWERS.get(kind).copied().unwrap_or(LEAVES)
}

/// The room the parasols over the tables among some `fittings` take up, for whatever must not
/// look through their cloth.
pub fn parasols(fittings: &[Fitting]) -> impl Iterator<Item = Awning> {
    let tables = fittings
        .iter()
        .filter(|fitting| fitting.kind == FittingKind::CafeTable);
    tables.map(|table| {
        let site = Site::at(table.point, f64::from(table.base_m));
        let (low_m, high_m, wide_m) = CANOPY_M;
        let middle_m = f64::midpoint(low_m, high_m);
        let middle = site.world(0.0, 0.0, middle_m);
        Awning {
            middle,
            half: [
                site.world(wide_m, 0.0, middle_m) - middle,
                site.world(0.0, 0.0, high_m) - middle,
                site.world(0.0, wide_m, middle_m) - middle,
            ],
        }
    })
}

/// The parasol over a table with a number, seen from over and from under it.
pub(crate) fn add_parasol(mesh: &mut BuiltMesh, site: &Site, number: u32, turn: f64) {
    let color = cloth_of(number);
    let (low_m, high_m, wide_m) = CANOPY_M;
    let (over, under) = (linear(color, 1.0), linear(color, 0.7));
    let edge_m = 0.13;
    let hem = ring(mesh, site, (low_m, wide_m, turn, 0.4), over);
    let edge = ring(mesh, site, (low_m + edge_m, wide_m, turn, 1.6), over);
    let top = ring(mesh, site, (high_m, 0.02, turn, 2.0), over);
    join(mesh, &hem, &edge);
    join(mesh, &edge, &top);
    // From below: across from where it is, each corner looks inward.
    let edge = ring(
        mesh,
        site,
        (low_m + edge_m, 0.01 - wide_m, turn, -2.0),
        under,
    );
    let top = ring(mesh, site, (high_m - 0.03, -0.02, turn, -2.0), under);
    let hem = ring(mesh, site, (low_m, 0.01 - wide_m, turn, -0.4), under);
    let turned = |ring: [Option<u32>; SIDES]| {
        let mut ring = ring;
        ring.reverse();
        ring
    };
    let (edge, top, hem) = (turned(edge), turned(top), turned(hem));
    join(mesh, &hem, &edge);
    join(mesh, &edge, &top);
}

/// The plants in a box with a number.
pub(crate) fn add_plants(mesh: &mut BuiltMesh, site: &Site, number: u32, heading_rad: f64) {
    let (sin, cos) = heading_rad.sin_cos();
    let mut rng = SeededRng::new(u64::from(number));
    let flowers = FLOWERS
        .get(rng.index(FLOWERS.len()))
        .copied()
        .unwrap_or(LEAVES);
    for (along_m, high_m, wide_m) in PLANTS_M {
        let foot = site.moved(cos * along_m, -sin * along_m);
        let high_m = high_m * rng.range(0.92, 1.08);
        let turn = rng.range(0.0, PI);
        let part = |share: f64| EARTH_M + (high_m - EARTH_M) * share;
        let (leaves, blooms) = (linear(LEAVES, 1.0), linear(flowers, 1.0));
        let low = ring(mesh, &foot, (part(0.0), wide_m * 0.8, turn, 0.0), leaves);
        let wide = ring(mesh, &foot, (part(0.5), wide_m, turn, 0.4), leaves);
        join(mesh, &low, &wide);
        let wide = ring(mesh, &foot, (part(0.5), wide_m, turn, 0.8), blooms);
        let round = ring(mesh, &foot, (part(0.86), wide_m * 0.7, turn, 1.6), blooms);
        let top = ring(mesh, &foot, (part(1.0), 0.02, turn, 4.0), blooms);
        join(mesh, &wide, &round);
        join(mesh, &round, &top);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fittings::fittings;
    use crate::lights::tests::street;
    use crate::tile::{Building, Purpose, Roof};

    const CAFE: u8 = 1;

    /// A street with a cafe whose wall is `back_m` metres from its middle.
    pub(crate) fn before_a_cafe(back_m: f64) -> BuiltTile {
        let mut tile = street();
        let at = |east_m: f64, north_m: f64| {
            GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
        };
        let base_m = tile.roads[0].points[1].height_m;
        tile.trees.clear();
        tile.standing.clear();
        tile.buildings = vec![Building {
            footprint: vec![
                at(100.0, back_m),
                at(116.0, back_m),
                at(116.0, back_m + 12.0),
                at(100.0, back_m + 12.0),
            ],
            base_m,
            height_m: 5.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200; 3],
            roof_color: [120; 3],
            purpose: Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        }];
        tile.places = vec![Place {
            building: 0,
            edge: 0,
            along: 0.5,
            floor_m: base_m,
            kind: CAFE,
            seed: 9,
            letting: Default::default(),
        }];
        tile
    }

    #[test]
    fn a_cafe_has_tables_where_people_can_still_walk_past() {
        let tile = before_a_cafe(14.0);
        let serves = |kind| kind == CAFE;
        let others = fittings(&tile, &[]);
        let tables = street_tables(&tile, &others, &serves);
        assert!((2..=4).contains(&tables.len()), "{tables:?}");
        for table in &tables {
            assert_eq!(table.kind, FittingKind::CafeTable);
            let north_m = (table.point.latitude_deg - 34.0086) * 110_900.0;
            assert!((north_m - 14.0 + TABLE_OUT_M).abs() < 0.1, "{table:?}");
            assert!(table.heading_rad.cos() < -0.99, "{table:?}");
        }
        let mut numbers: Vec<u32> = tables.iter().map(|table| table.number).collect();
        numbers.dedup();
        assert_eq!(numbers.len(), tables.len());
        // A look from a head under a parasol to a place behind and above is stopped by it.
        let cloths: Vec<Awning> = parasols(&tables).collect();
        assert_eq!(cloths.len(), tables.len());
        let site = Site::at(tables[0].point, f64::from(tables[0].base_m));
        let (head, above) = (site.world(0.4, 0.0, 1.6), site.world(0.9, 0.0, 3.0));
        assert!(cloths[0].met(head, above).is_some());
        assert!(cloths[0].met(head, site.world(4.0, 0.0, 1.9)).is_none());
        // None in the way, and none before a shop that sells something else.
        let near = before_a_cafe(8.0);
        assert!(street_tables(&near, &fittings(&near, &[]), &serves).is_empty());
        assert!(street_tables(&tile, &others, &|_| false).is_empty());
    }

    #[test]
    fn a_street_for_people_on_foot_has_boxes_of_flowers_across_from_its_lights() {
        let mut tile = street();
        tile.trees.clear();
        tile.buildings.clear();
        tile.places.clear();
        tile.standing.clear();
        tile.roads[0].kind = RoadKind::Path;
        tile.roads[0].width_m = 3.6;
        let boxes = street_tables(&tile, &[], &|_| false);
        assert!(boxes.len() > 5, "{}", boxes.len());
        assert!(boxes.iter().all(|thing| thing.kind == FittingKind::Planter));
        let lights = crate::lights::street_lights(&tile);
        for (thing, light) in boxes.iter().zip(&lights) {
            let apart = (thing.point.latitude_deg - light.point.latitude_deg) * 110_900.0;
            assert!((apart.abs() - 2.0 * ON_FOOT_OUT_M).abs() < 0.2, "{apart}");
        }
    }
}
