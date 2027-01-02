use super::*;
use crate::fittings::fittings;
use crate::lights::street_lights;
use crate::tile::{RoadPoint, Standing};

const HERE: GeoPoint = GeoPoint {
    longitude_deg: -118.4902,
    latitude_deg: 34.0171,
};

fn house(at: GeoPoint, wide_m: f64) -> Building {
    Building {
        footprint: [(0.0, 0.0), (wide_m, 0.0), (wide_m, 9.0), (0.0, 9.0)]
            .map(|corner| beside(at, corner))
            .to_vec(),
        base_m: -3.0,
        height_m: 6.0,
        roof: Roof::Gabled,
        roof_height_m: 2.0,
        wall_color: [200, 190, 180],
        roof_color: [90, 60, 50],
        purpose: Purpose::House,
        style: Style::Plain,
        ground_m: vec![0.0, 0.5, 0.6, 0.1],
        courts: Vec::new(),
        stilts: None,
    }
}

fn tile() -> BuiltTile {
    let (latitude, longitude) = (
        HERE.latitude_deg.to_radians(),
        HERE.longitude_deg.to_radians(),
    );
    let mut tile = BuiltTile::empty(TileId::containing(15, latitude, longitude));
    // Two in a row that begin at the same corner.
    tile.buildings = vec![house(HERE, 12.0), house(HERE, -12.0)];
    tile.places = vec![
        Place {
            building: 0,
            edge: 1,
            along: 0.5,
            floor_m: -2.4,
            kind: 3,
            seed: 9,
            letting: Default::default(),
        },
        Place {
            building: 1,
            edge: 1,
            along: 0.5,
            floor_m: -2.4,
            kind: 4,
            seed: 8,
            letting: Default::default(),
        },
    ];
    tile.trees = (0..3)
        .map(|number| Tree {
            point: beside(HERE, (30.0 + 5.0 * f64::from(number), 0.0)),
            base_m: -3.0,
            height_m: 8.0,
            crown_radius_m: 2.0,
            species: TreeSpecies::ALL[0],
        })
        .collect();
    tile.standing = vec![Standing {
        kind: FittingKind::Bench,
        point: beside(HERE, (20.0, 40.0)),
        base_m: -3.0,
        heading_rad: None,
    }];
    tile
}

fn taken(kind: TakenKind, at: GeoPoint) -> Taken {
    Taken { kind, at }
}

fn all_kinds() -> impl Iterator<Item = TakenKind> {
    let fittings = FittingKind::all().map(TakenKind::Fitting);
    use TakenKind::{Building, Fence, Light, Tree};
    [Building, Tree, Light, Fence].into_iter().chain(fittings)
}

#[test]
fn every_kind_has_a_word_of_its_own() {
    let mut words: Vec<String> = all_kinds().map(TakenKind::word).collect();
    for kind in all_kinds() {
        let can = kind.can_be_taken();
        assert_eq!(TakenKind::from_word(&kind.word()), can.then_some(kind));
        assert!(
            !kind.word().contains(char::is_whitespace),
            "{}",
            kind.word()
        );
    }
    let many = words.len();
    words.sort();
    words.dedup();
    assert_eq!(words.len(), many);
}

#[test]
fn what_is_taken_is_gone_and_the_rest_keeps_its_number() {
    let mut whole = tile();
    whole.change(&Changes::default());
    let second = whole.buildings[1].known_at().unwrap();
    let changes = Changes {
        lets: None,
        taken: vec![
            taken(TakenKind::Building, second),
            taken(TakenKind::Tree, whole.trees[1].point),
            taken(TakenKind::Tree, beside(HERE, (400.0, 0.0))),
        ],
        added: Vec::new(),
        ..Changes::default()
    };
    let mut changed = whole.clone();
    changed.change(&changes);
    assert_eq!(changed.buildings.len(), 2);
    assert!(
        changed.buildings[1].footprint.is_empty(),
        "the right one of the two"
    );
    assert_eq!(changed.buildings[0], whole.buildings[0]);
    assert_eq!(changed.places, whole.places[..1]);
    assert_eq!(changed.trees.len(), 3);
    assert!(changed.trees[1].is_gone() && !changed.trees[0].is_gone());
    assert_eq!(changed.changed.by.taken.len(), 2, "one is no part of it");
    // Reading it again with the same gives the same, and with others not.
    assert!(!changed.would_change(&changes));
    assert!(changed.would_change(&Changes::default()));
    assert!(whole.would_change(&changes));
    assert!(!whole.would_change(&Changes {
        lets: None,
        taken: vec![taken(TakenKind::Tree, beside(HERE, (400.0, 0.0)))],
        added: Vec::new(),
        ..Changes::default()
    }));
}

#[test]
fn a_fence_goes_and_a_wall_that_holds_up_the_ground_stays() {
    let mut whole = tile();
    let point = |east: f64| RoadPoint {
        point: beside(HERE, (east, -20.0)),
        height_m: -3.0,
    };
    for kind in [BarrierKind::Hedge, BarrierKind::RetainingWall] {
        whole.barriers.push(Barrier {
            kind,
            height_m: 1.5,
            points: vec![point(0.0), point(10.0)],
        });
    }
    let at = whole.barriers[0].known_at().unwrap();
    assert!(whole.barriers[1].known_at().is_none());
    whole.change(&Changes {
        lets: None,
        taken: vec![taken(TakenKind::Fence, at)],
        added: Vec::new(),
        ..Changes::default()
    });
    assert_eq!(whole.barriers[0].height_m, 0.0);
    assert_eq!(whole.barriers[1].height_m, 1.5);
}

/// What is put down in the tests: one of each.
fn put_down() -> Vec<Added> {
    let whole = tile();
    let (shell, _) = Shell::of(&whole.buildings, &whole.places, 0).unwrap();
    let things = [
        MapThing::Building(Arc::new(shell)),
        MapThing::Tree {
            species: TreeSpecies::ALL[2],
            height_m: 11.0,
            crown_m: 3.0,
        },
        MapThing::Light {
            height_m: 7.0,
            charges: true,
        },
        MapThing::Fitting {
            kind: FittingKind::Bench,
            like: 5,
        },
    ];
    let things = things.into_iter().zip(1..);
    things
        .map(|(thing, number)| Added {
            thing,
            at: beside(HERE, (0.0, 30.0 * f64::from(number))),
            base_m: -2.0,
            facing_rad: 0.5,
        })
        .collect()
}

#[test]
fn what_is_put_down_comes_after_what_the_tile_has() {
    let mut tile = tile();
    let lights = street_lights(&tile).len();
    let changes = Changes {
        lets: None,
        taken: Vec::new(),
        added: put_down(),
        ..Changes::default()
    };
    tile.change(&changes);
    assert_eq!(tile.changed.had, (2, 3));
    assert_eq!((tile.buildings.len(), tile.trees.len()), (3, 4));
    let (put, place) = (&tile.buildings[2], tile.places.last().unwrap());
    assert_eq!((put.base_m, put.height_m), (-2.0, 6.0));
    assert_eq!((place.building, place.kind, place.seed), (2, 3, 9));
    assert!((place.floor_m + 1.4).abs() < 1e-5, "{}", place.floor_m);
    let middle = middle_of(&put.footprint).unwrap();
    assert!(apart_m(middle, changes.added[0].at) < 0.001);
    let all = street_lights(&tile);
    assert_eq!(all.len(), lights + 1);
    assert!(all.last().unwrap().charges);

    let mut things = fittings(&tile, &[]);
    let before = things.len();
    tile.change_things(&mut things);
    assert_eq!(things.len(), before + 1);
    let bench = things.last().unwrap();
    assert!(Changed::is_added_thing(bench.number));
    assert_eq!(bench.kind.look(bench.number), bench.kind.look(5));

    // The next tile, and a far coarser one, have none of it.
    let far = TileId::containing(15, HERE.latitude_deg.to_radians(), -2.0);
    assert_eq!(changes.added_to(far).count(), 0);
    let whole_town = TileId::containing(
        11,
        HERE.latitude_deg.to_radians(),
        HERE.longitude_deg.to_radians(),
    );
    assert_eq!(changes.added_to(whole_town).count(), 0);
}

#[test]
fn a_thing_that_is_taken_is_no_longer_among_those_along_the_street() {
    let mut tile = tile();
    let mut things = fittings(&tile, &[]);
    let bench = *things.last().unwrap();
    tile.change(&Changes {
        lets: None,
        taken: vec![taken(TakenKind::Fitting(bench.kind), bench.point)],
        added: Vec::new(),
        ..Changes::default()
    });
    assert_eq!(fittings(&tile, &[]), things, "nothing comes in its place");
    tile.change_things(&mut things);
    assert!(things.iter().all(|thing| thing.number != bench.number));
}

#[test]
fn a_building_taken_and_put_back_where_it_was_is_the_same() {
    let whole = tile();
    let (shell, middle) = Shell::of(&whole.buildings, &whole.places, 0).unwrap();
    let back = shell.building(&Added {
        thing: MapThing::Building(Arc::new(shell.clone())),
        at: middle,
        base_m: -3.0,
        facing_rad: 0.0,
    });
    for (a, b) in back.footprint.iter().zip(&whole.buildings[0].footprint) {
        assert!(apart_m(*a, *b) < 0.001);
    }
    assert_eq!(back.ground_m, whole.buildings[0].ground_m);
}

#[test]
fn a_building_stands_on_the_ground_where_it_is_put() {
    let whole = tile();
    let (shell, middle) = Shell::of(&whole.buildings, &whole.places, 0).unwrap();
    // Up to the north by one in ten.
    let slope = |at: GeoPoint| {
        Some(50.0 + (at.latitude_deg - middle.latitude_deg) * METRES_PER_DEGREE * 0.1)
    };
    let (on_hill, foot_m) = shell.on_ground(middle, 0.0, &slope).unwrap();
    assert!((foot_m - 49.55).abs() < 0.01, "{foot_m}");
    assert!(
        (on_hill.ground_m[2] - 0.9).abs() < 0.01,
        "{:?}",
        on_hill.ground_m
    );
    let floor_m = on_hill.inside[0].floor_m;
    assert!((0.4..0.6).contains(&floor_m), "{floor_m}");
    let (on_flat, _) = shell.on_ground(middle, 0.0, &|_| Some(3.0)).unwrap();
    assert!(on_flat.ground_m.is_empty());
    assert!(shell.on_ground(middle, 0.0, &|_| None).is_none());
}

#[test]
fn changes_come_back_as_they_were_written() {
    let changes = Changes {
        lets: None,
        taken: vec![
            taken(TakenKind::Building, HERE),
            taken(TakenKind::Fitting(FittingKind::Bench), HERE),
        ],
        added: put_down(),
        ..Changes::default()
    };
    let mut w = ByteWriter::new();
    changes.write(&mut w);
    let bytes = w.into_bytes();
    let back = Changes::read(&mut ByteReader::new(&bytes)).unwrap();
    assert_eq!(back, changes);
    for end in 0..bytes.len() {
        assert!(Changes::read(&mut ByteReader::new(&bytes[..end])).is_err());
    }
}

#[test]
fn a_thing_is_drawn_by_itself_on_its_foot() {
    let shell = Shell {
        outline_m: vec![(-5.0, -3.0), (5.0, -3.0), (5.0, 3.0), (-5.0, 3.0)],
        ground_m: Vec::new(),
        height_m: 6.0,
        roof: Roof::Flat,
        roof_height_m: 0.0,
        wall_color: [200; 3],
        roof_color: [90; 3],
        purpose: Purpose::House,
        style: Style::Plain,
        inside: Vec::new(),
    };
    let light = MapThing::Light {
        height_m: 8.0,
        charges: false,
    };
    let bench = MapThing::Fitting {
        kind: FittingKind::Bench,
        like: 3,
    };
    for (thing, high_m, wide_m) in [
        (MapThing::Building(Arc::new(shell)), 6.0, 5.0),
        (light, 8.0, 2.0),
        (bench, 0.85, 0.85),
    ] {
        let mesh = thing.mesh();
        let most = |axis: usize| {
            (mesh.positions.iter()).fold(f32::MIN, |most, at| most.max(at[axis].abs()))
        };
        assert!(!mesh.indices.is_empty(), "{thing:?}");
        assert!((most(1) - high_m).abs() < 1.5, "{thing:?}: {}", most(1));
        assert!(
            most(0).max(most(2)) < wide_m + 1.0,
            "{thing:?}: {}, {}",
            most(0),
            most(2)
        );
    }
}

#[test]
fn a_building_is_known_in_a_coarser_tile_that_has_less_of_it() {
    let mut finest = tile();
    finest.buildings = vec![house(HERE, 12.0), house(beside(HERE, (-0.5, 0.0)), 5.0)];
    let at = finest.buildings[0].known_at().unwrap();
    let changes = Changes {
        lets: None,
        taken: vec![Taken {
            kind: TakenKind::Building,
            at,
        }],
        added: Vec::new(),
        ..Changes::default()
    };
    let mut coarser = finest.clone();
    coarser.id = coarser.id.parent().unwrap();
    // Without its last corner its middle is elsewhere.
    coarser.buildings[0].footprint.pop();
    coarser.buildings[0].ground_m.pop();
    let moved_m = apart_m(coarser.buildings[0].known_at().unwrap(), at);
    assert!(
        (SAME_WITHIN_M..SAME_AFAR_WITHIN_M).contains(&(moved_m + 0.1)),
        "{moved_m}"
    );
    for tile in [&mut finest, &mut coarser] {
        tile.change(&changes);
        assert!(tile.buildings[0].footprint.is_empty());
        assert_eq!(tile.buildings[1].footprint.len(), 4);
    }
}

#[test]
fn shops_change_hands_with_the_days_and_those_put_down_do_not() {
    let day = 19_723 + 4_000;
    let lets = |day: i64| crate::Lets {
        day,
        terms: crate::Terms {
            trades_days: 900.0,
            empty_days: 60.0,
            closing_days: 20.0,
            fitting_days: 10.0,
            opening_days: 10.0,
        },
        follow: vec![vec![0]; 5],
        ..Default::default()
    };
    let changes = |day: i64, added| Changes {
        taken: Vec::new(),
        added,
        lets: Some(Arc::new(lets(day))),
        ..Changes::default()
    };
    let as_mapped = tile();
    let mut tile = tile();
    let now = changes(day, put_down());
    tile.change(&now);
    let of_map: Vec<(u8, u32)> = tile.places.iter().map(Place::of_map).collect();
    assert_eq!(of_map[..2], [(3, 9), (4, 8)]);
    for place in &tile.places[..2] {
        assert_eq!(
            ((place.kind, place.seed), place.letting.stage),
            lets(day).now(place.of_map())
        );
        assert_ne!(place.seed, place.of_map().1);
    }
    let own = &tile.places[2];
    assert_eq!(
        (own.of_map(), own.letting),
        ((own.kind, own.seed), Letting::default())
    );
    // It is read again when somebody else has a shop, and not otherwise.
    assert!(!tile.would_change(&now));
    assert!(tile.would_change(&changes(day + 1_500, put_down())));
    assert!(tile.would_change(&Changes {
        lets: None,
        ..now.clone()
    }));
    assert!(!as_mapped.would_change(&Changes::default()));
    // The day is written down with the rest.
    let mut w = ow_wire::ByteWriter::new();
    now.write(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(
        Changes::read(&mut ow_wire::ByteReader::new(&bytes)).unwrap(),
        now
    );
}
