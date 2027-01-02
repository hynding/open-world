use super::*;
use crate::bridge::bridges_mesh;
use crate::lights::tests::street;
use crate::{Changes, deck_height_m, streets_mesh};

const M: f64 = 1.0 / METRES_PER_DEGREE;

/// A bridge 100 m long over a motorway, with a footpath beside it on the same deck, and the
/// point where they cross.
fn crossing() -> (BuiltTile, GeoPoint) {
    let mut tile = street();
    let middle = tile.id.bounds().center();
    let at = GeoPoint::new(middle.longitude_deg(), middle.latitude_deg());
    let slim = middle.latitude_rad.cos();
    let point = |east: f64, north: f64, height_m: f32| RoadPoint {
        point: GeoPoint::new(
            at.longitude_deg + east * M / slim,
            at.latitude_deg + north * M,
        ),
        height_m,
    };
    let over = |north: f64, kind, width_m| Road {
        points: [-80.0, -50.0, 50.0, 80.0]
            .map(|east| point(east, north, 30.0))
            .to_vec(),
        width_m,
        kind,
        bridges: vec![(1, 2)],
        ..Road::default()
    };
    tile.buildings.clear();
    tile.roads = vec![
        over(0.0, RoadKind::Minor, 8.0),
        Road {
            points: vec![point(0.0, -80.0, 20.0), point(0.0, 80.0, 20.0)],
            width_m: 14.0,
            kind: RoadKind::Motorway,
            ..Road::default()
        },
        over(5.2, RoadKind::Path, 1.5),
    ];
    (tile, at)
}

/// The tile as it is when it is read with the part over the motorway down.
fn broken() -> (BuiltTile, GeoPoint, BridgePart) {
    let (mut tile, at) = crossing();
    let parts = bridge_parts(&tile);
    let over = parts.iter().filter(|part| part.kind == RoadKind::Minor);
    let over: Vec<&BridgePart> = over.collect();
    // Four columns 20 m apart.
    assert_eq!(over.len(), 5, "{parts:?}");
    let part = over[2].clone();
    tile.change(&Changes {
        down: vec![part.clone()],
        ..Changes::default()
    });
    (tile, at, part)
}

#[test]
fn a_bridge_is_as_many_parts_as_there_are_spaces_between_its_columns() {
    let (tile, at) = crossing();
    let parts = bridge_parts(&tile);
    let plan = plan_about(at);
    let long_m = |part: &BridgePart| {
        let (from, to) = (plan(part.line[0].0), plan(part.line[part.line.len() - 1].0));
        hypot(to.0 - from.0, to.1 - from.1)
    };
    for part in parts.iter().filter(|part| part.kind == RoadKind::Minor) {
        assert!((18.0..19.9).contains(&long_m(part)), "{}", long_m(part));
    }
    // A footbridge is one.
    let on_foot: Vec<&BridgePart> = parts
        .iter()
        .filter(|it| it.kind == RoadKind::Path)
        .collect();
    assert_eq!(on_foot.len(), 1);
    assert!((99.0..99.4).contains(&long_m(on_foot[0])));
}

#[test]
fn where_a_part_is_down_there_is_neither_deck_nor_road() {
    let (tile, at, _) = broken();
    assert_eq!(
        tile.roads.len(),
        5,
        "the street and its path go on beyond the gap"
    );
    assert_eq!(deck_height_m(&tile, at, 31.0), None);
    let aside = |east: f64| {
        let slim = at.latitude_deg.to_radians().cos();
        GeoPoint::new(at.longitude_deg + east * M / slim, at.latitude_deg)
    };
    assert!(deck_height_m(&tile, aside(15.0), 31.0).is_some());
    assert!(deck_height_m(&tile, aside(-15.0), 31.0).is_some());
    let frame = LocalFrame::at(Geodetic::from_degrees(
        at.latitude_deg,
        at.longitude_deg,
        20.0,
    ));
    for mesh in [streets_mesh(&tile, &[]), bridges_mesh(&tile)] {
        let over_the_gap = mesh.positions.iter().filter(|[x, y, z]| {
            let world = mesh.center + DVec3::new(f64::from(*x), f64::from(*y), f64::from(*z));
            let local = frame.to_local(world);
            local.x.abs() < 9.0 && local.z.abs() < 9.0 && local.y > 5.0
        });
        assert_eq!(over_the_gap.count(), 0);
    }
}

#[test]
fn the_columns_stay_where_they_were() {
    let (whole, _) = crossing();
    let (cut, _, _) = broken();
    let places = |tile: &BuiltTile| {
        let (lines, local) = lines_of(tile);
        let way = InTheWay::new(tile, &lines, &local);
        let mut at: Vec<f64> = Vec::new();
        for (own, (road, line)) in tile.roads.iter().zip(&lines).enumerate() {
            let laid = Laid::new(road, line);
            for (_, _, columns) in bridges_along(road, own, &laid, &way) {
                at.extend(columns.iter().map(|at_m| laid.at(*at_m).unwrap().at.0));
            }
        }
        at.sort_by(f64::total_cmp);
        at
    };
    let (before, after) = (places(&whole), places(&cut));
    assert_eq!(before.len(), 4);
    assert_eq!(after.len(), 4, "{after:?}");
    for (a, b) in before.iter().zip(&after) {
        assert!((a - b).abs() < 0.05, "{before:?} {after:?}");
    }
}

#[test]
fn a_tile_is_read_again_when_a_part_falls_and_when_it_is_mended() {
    let (whole, _) = crossing();
    let (cut, _, part) = broken();
    let down = Changes {
        down: vec![part],
        ..Changes::default()
    };
    assert!(whole.would_change(&down) && !cut.would_change(&down));
    assert!(cut.would_change(&Changes::default()));
    assert_eq!(cut.with_bridges_whole().roads, whole.roads);
    let mut w = ByteWriter::new();
    down.write(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(Changes::read(&mut ByteReader::new(&bytes)), Ok(down));
    for end in 0..bytes.len() {
        assert!(Changes::read(&mut ByteReader::new(&bytes[..end])).is_err());
    }
}

#[test]
fn two_parts_side_by_side_and_all_of_a_bridge_can_be_down() {
    let (mut tile, _) = crossing();
    let parts = bridge_parts(&tile);
    tile.change(&Changes {
        down: parts.clone(),
        ..Changes::default()
    });
    let left = bridge_parts(&tile);
    assert_eq!(left, [], "nothing more can fall");
    // Each column still stands, with what was right over it.
    let pieces = tile
        .roads
        .iter()
        .filter(|road| road.kind == RoadKind::Minor);
    assert_eq!(pieces.count(), 2 + 4);
}

#[test]
fn a_railway_holds() {
    let (mut tile, _) = crossing();
    tile.roads[0].kind = RoadKind::Rail;
    assert!(
        bridge_parts(&tile)
            .iter()
            .all(|part| part.kind != RoadKind::Rail)
    );
}
