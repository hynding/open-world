//! What lies and stands about on the floating docks of a harbour: boxes, steps, hoses, rope and
//! fenders, pots and nets.
//!
//! The map knows nothing of it. What stands where follows from the dock's own place, so that
//! everybody who holds the tile sees the same, and nothing of it is in a tile's file. Nothing
//! stands where another dock leads off or goes across, nor at an end, where people step on and off.
//!
//! What somebody puts down on a floating dock while building goes up and down with it too.

use crate::car_park::{Laid, dot, each_area, left_of, point_at};
use crate::changes::TakenKind;
use crate::docks::{AFLOAT_M, NARROW_M, PAST_BOATS, has_docks};
use crate::fittings::{Fitting, FittingKind};
use crate::grounds::seed_of;
use crate::outdoors::OutdoorKind;
use crate::paint::Plan;
use crate::tile::{BuiltTile, GeoPoint, PavedKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{SeededRng, hypot};

/// How far apart the places for things on a wide dock are, and how far from its ends the
/// first and the last may be, in metres.
const APART_M: f64 = 5.0;
const OFF_ENDS_M: f64 = 2.2;
/// How far from the end in the water of a narrow dock its one thing lies, in metres: inside of
/// the pile there.
const OFF_TIP_M: f64 = 1.5;
/// How far from the edge of its dock a thing keeps, in metres.
const OFF_EDGE_M: f64 = 0.1;
/// How much room there is between a thing and another dock, or another thing, in metres.
const CLEAR_M: f64 = 0.4;
/// How far apart the places are that stand for a dock that floats, in metres.
const FLOATS_APART_M: f64 = 12.0;
/// The share of the narrow docks that have something on them.
const ON_NARROW: f64 = 0.45;

/// The number of the first thing on the docks of a tile, past those of the boats there.
const FIRST_NUMBER: u32 = PAST_BOATS;

/// A kind of thing: how likely it is, what it is, and whether one can run into it.
type Kind = (f64, OutdoorKind, bool);

/// What stands along the wide docks. What is left over is a gap.
const ON_WIDE: [Kind; 15] = [
    (0.2, OutdoorKind::DockBox, true),
    (0.06, OutdoorKind::DockSteps, true),
    (0.05, OutdoorKind::WaterHosePost, false),
    (0.05, OutdoorKind::ShorePowerPost, false),
    (0.05, OutdoorKind::LifeRingPost, false),
    (0.04, OutdoorKind::BoatFenders, false),
    (0.04, OutdoorKind::DockCart, true),
    (0.03, OutdoorKind::CrabPot, false),
    (0.03, OutdoorKind::FishCrates, false),
    (0.03, OutdoorKind::NetHeap, false),
    (0.03, OutdoorKind::RopeMat, false),
    (0.02, OutdoorKind::FishCleaningTable, true),
    (0.02, OutdoorKind::RopeBarrel, true),
    (0.015, OutdoorKind::BuoyHeap, false),
    (0.01, OutdoorKind::BaitTank, true),
];

/// What lies on the narrow ones, as shares of those that have something.
const ON_NARROW_ONES: [Kind; 5] = [
    (0.4, OutdoorKind::RopeMat, false),
    (0.2, OutdoorKind::DockSteps, false),
    (0.15, OutdoorKind::CrabPot, false),
    (0.15, OutdoorKind::FishCrates, false),
    (0.1, OutdoorKind::DockCleat, false),
];

/// Something lower than this can be stepped over, in metres.
const STEPPED_OVER_M: f64 = 0.3;

/// One thing on a dock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockThing {
    /// What it is and where. Its foot is not over the ellipsoid as that of other things is, but
    /// over the sea, in metres: the dock floats.
    pub thing: Fitting,
    /// Whether one can run into it.
    pub is_solid: bool,
}

/// A straight part of a dock: the middle of its deck from one place to another, in metres east
/// and north, how wide it is, in metres, and how high over the sea.
struct Stretch {
    from: Plan,
    to: Plan,
    wide_m: f64,
    deck_m: f32,
}

fn middle(a: Plan, b: Plan) -> Plan {
    ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)
}

fn apart_m(a: Plan, b: Plan) -> f64 {
    hypot(b.0 - a.0, b.1 - a.1)
}

/// How far a place is from a line between two others, in metres.
fn off_m(at: Plan, (a, b): (Plan, Plan)) -> f64 {
    let way = (b.0 - a.0, b.1 - a.1);
    let on = ((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1) / dot(way, way).max(1e-9);
    let on = on.clamp(0.0, 1.0);
    apart_m(at, (a.0 + way.0 * on, a.1 + way.1 * on))
}

/// The stretches of a dock, in order, and whether each floats.
fn spans(laid: &Laid<'_>) -> Vec<(Stretch, bool)> {
    let heights = laid.area.outline.iter().map(|corner| corner.height_m);
    let corners: Vec<(Plan, f32)> = laid.corners.iter().copied().zip(heights).collect();
    let half = corners.len() / 2;
    let across = corners.iter().zip(corners.iter().rev()).take(half);
    let across: Vec<_> = across.collect();
    let pairs = across.windows(2).filter_map(|pair| {
        let &[(left, right), (next_left, next_right)] = pair else {
            return None;
        };
        let floats = [left, right, next_left, next_right]
            .iter()
            .all(|corner| corner.1 <= AFLOAT_M);
        let stretch = Stretch {
            from: middle(left.0, right.0),
            to: middle(next_left.0, next_right.0),
            wide_m: apart_m(left.0, right.0),
            deck_m: left.1,
        };
        Some((stretch, floats))
    });
    pairs.collect()
}

fn pick(kinds: &[Kind], mut drawn: f64) -> Option<&Kind> {
    kinds.iter().find(|(share, ..)| {
        drawn -= share;
        drawn < 0.0
    })
}

/// Places along the docks that float in a tile, at height 0 and no farther than 12 m apart.
pub fn floats(tile: &BuiltTile) -> Vec<Geodetic> {
    let mut found = Vec::new();
    if !has_docks(tile) {
        return found;
    }
    each_area(tile, &mut |_, laid, frame| {
        if laid.area.kind == PavedKind::Dock {
            let afloat = spans(laid).into_iter().filter(|(_, floats)| *floats);
            for (stretch, _) in afloat {
                let many = (apart_m(stretch.from, stretch.to) / FLOATS_APART_M - 1e-3).ceil();
                let many = many.max(1.0) as u32;
                found.extend((0..many).map(|part| {
                    let share = (f64::from(part) + 0.5) / f64::from(many);
                    let on = |from: f64, to: f64| from + (to - from) * share;
                    let (from, to) = (stretch.from, stretch.to);
                    let at = point_at(frame, (on(from.0, to.0), on(from.1, to.1)));
                    Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0)
                }));
            }
        }
    });
    found
}

/// Everything that stands on the floating docks of a tile.
///
/// What was taken away is not among them, and what was put down on them is.
pub fn dock_things(tile: &BuiltTile) -> Vec<DockThing> {
    let mut things: Vec<DockThing> = Vec::new();
    if !has_docks(tile) {
        return things;
    }
    // The middles of all decks, gangways too, each with half its width.
    let mut decks: Vec<(u32, Plan, Plan, f64)> = Vec::new();
    each_area(tile, &mut |index, laid, _| {
        if laid.area.kind == PavedKind::Dock {
            let all = spans(laid).into_iter();
            decks.extend(all.map(|(it, _)| (index, it.from, it.to, it.wide_m * 0.5)));
        }
    });
    // Where each thing is, and how far it reaches along its dock, in metres.
    let mut taken: Vec<(Plan, f64)> = Vec::new();
    each_area(tile, &mut |index, laid, frame| {
        if laid.area.kind != PavedKind::Dock {
            return;
        }
        let mut rng = SeededRng::new(seed_of(laid) ^ 0x646f_636b);
        let floating = spans(laid).into_iter().filter(|(_, floats)| *floats);
        let all: Vec<Stretch> = floating.map(|(stretch, _)| stretch).collect();
        let count = all.len();
        for (number, stretch) in all.iter().enumerate() {
            let length_m = apart_m(stretch.from, stretch.to);
            if length_m < OFF_ENDS_M * 2.0 {
                continue;
            }
            let along = (
                (stretch.to.0 - stretch.from.0) / length_m,
                (stretch.to.1 - stretch.from.1) / length_m,
            );
            let left = left_of(along);
            let is_narrow = stretch.wide_m < NARROW_M;
            let places: Vec<f64> = if !is_narrow {
                let steps = ((length_m - OFF_ENDS_M * 2.0) / APART_M).floor() as u32;
                (0..=steps)
                    .map(|step| OFF_ENDS_M + f64::from(step) * APART_M)
                    .collect()
            } else if number + 1 == count && rng.chance(ON_NARROW) {
                vec![length_m - OFF_TIP_M]
            } else {
                Vec::new()
            };
            for ahead_m in places {
                let kinds: &[Kind] = if is_narrow { &ON_NARROW_ONES } else { &ON_WIDE };
                let drawn = rng.next_f64();
                let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
                let Some(&(_, kind, is_solid)) = pick(kinds, drawn) else {
                    continue;
                };
                let (long_m, deep_m, _) = kind.size_m();
                let aside_m = side * (stretch.wide_m * 0.5 - deep_m * 0.5 - OFF_EDGE_M).max(0.0);
                let at = (
                    stretch.from.0 + along.0 * ahead_m + left.0 * aside_m,
                    stretch.from.1 + along.1 * ahead_m + left.1 * aside_m,
                );
                let half_m = long_m * 0.5;
                let is_in_the_way = decks.iter().any(|(of, from, to, wide_m)| {
                    *of != index && off_m(at, (*from, *to)) < wide_m + half_m + CLEAR_M
                }) || (taken.iter())
                    .any(|(other, theirs_m)| apart_m(at, *other) < half_m + theirs_m + CLEAR_M);
                if is_in_the_way {
                    continue;
                }
                // Its front is to the middle of the dock.
                let way = (-left.0 * side, -left.1 * side);
                taken.push((at, half_m));
                things.push(DockThing {
                    thing: Fitting {
                        number: FIRST_NUMBER + things.len() as u32,
                        kind: FittingKind::Outdoor(kind),
                        point: point_at(frame, at),
                        base_m: stretch.deck_m,
                        heading_rad: way.0.atan2(way.1),
                    },
                    is_solid,
                });
            }
        }
    });
    let changed = &tile.changed;
    things.retain(|DockThing { thing, .. }| {
        !changed.has_taken(TakenKind::Fitting(thing.kind), thing.point)
    });
    let added = changed.added_things().into_iter().filter_map(|thing| {
        let base_m = floating_deck_m(tile, thing.point)?;
        Some(DockThing {
            thing: Fitting { base_m, ..thing },
            is_solid: thing.kind.size_m().2 > STEPPED_OVER_M,
        })
    });
    things.extend(added);
    things
}

/// How high over the sea the deck of the floating dock at a place is, in metres. `None` where
/// there is none.
pub(crate) fn floating_deck_m(tile: &BuiltTile, at: GeoPoint) -> Option<f32> {
    if !has_docks(tile) {
        return None;
    }
    let place = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0).to_ecef();
    let mut found = None;
    each_area(tile, &mut |_, laid, frame: &LocalFrame| {
        if laid.area.kind != PavedKind::Dock || found.is_some() {
            return;
        }
        let here = frame.to_local(place);
        let here = (here.x, -here.z);
        let on = spans(laid)
            .into_iter()
            .find(|(it, floats)| *floats && off_m(here, (it.from, it.to)) <= it.wide_m * 0.5);
        found = on.map(|(it, _)| it.deck_m);
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::changes::{Added, Changes, MapThing, Taken};
    use crate::tile::{PavedArea, RoadPoint};
    use ow_geo::TileId;
    use ow_math::DVec3;

    /// A long dock to the north with a gangway at its start and narrow docks to the east.
    fn harbour() -> (BuiltTile, LocalFrame) {
        let id = TileId::containing(15, 33.98_f64.to_radians(), -118.45_f64.to_radians());
        let frame = LocalFrame::at(id.bounds().center());
        let corner = |(east, north): Plan, height_m: f32| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m,
            }
        };
        let mut tile = BuiltTile::empty(id);
        let mut dock = |line: &[(Plan, f32)], half: Plan| {
            let left = line
                .iter()
                .map(|(at, h)| corner((at.0 - half.0, at.1 - half.1), *h));
            let right =
                (line.iter().rev()).map(|(at, h)| corner((at.0 + half.0, at.1 + half.1), *h));
            tile.areas.push(PavedArea {
                kind: PavedKind::Dock,
                outline: left.chain(right).collect(),
            });
        };
        dock(
            &[((0.0, -10.0), 3.0), ((0.0, 0.0), 0.5), ((0.0, 200.0), 0.5)],
            (1.2, 0.0),
        );
        for number in 1..14_u8 {
            let north = f64::from(number) * 14.0;
            dock(&[((0.0, north), 0.5), ((12.0, north), 0.5)], (0.0, -0.5));
        }
        (tile, frame)
    }

    #[test]
    fn places_lie_along_the_docks_that_float_and_not_on_the_gangway() {
        let (tile, frame) = harbour();
        let places = floats(&tile);
        // Seventeen along the long one and one on each of the thirteen narrow ones.
        assert_eq!(places.len(), 17 + 13);
        for place in places {
            let at = frame.to_local(place.to_ecef());
            assert!(at.z < 0.0 && at.x > -0.1, "{at:?} is on the gangway");
        }
    }

    #[test]
    fn things_stand_on_the_docks_and_out_of_the_way() {
        let (tile, frame) = harbour();
        let things = dock_things(&tile);
        assert!((14..45).contains(&things.len()), "{}", things.len());
        assert_eq!(things, dock_things(&tile));
        for DockThing { thing, .. } in &things {
            let at =
                Geodetic::from_degrees(thing.point.latitude_deg, thing.point.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            let (east, north) = (at.x, -at.z);
            let (long_m, deep_m, _) = thing.kind.size_m();
            assert_eq!(thing.base_m, 0.5);
            if east > 1.3 {
                // At the tip of a narrow one.
                assert!((10.0..11.5).contains(&east), "{thing:?} {east}");
                continue;
            }
            assert!(
                east.abs() + deep_m * 0.5 < 1.2,
                "{thing:?} is over the edge"
            );
            assert!((2.0..198.0).contains(&north), "{thing:?} {north}");
            let off_m = (north / 14.0 - (north / 14.0).round()).abs() * 14.0;
            assert!(
                off_m > 0.5 + long_m * 0.5 || north > 190.0,
                "{thing:?} {off_m}"
            );
            // It has its back to the water.
            assert!(thing.heading_rad.sin() * east < 0.0, "{thing:?}");
        }
    }

    #[test]
    fn there_is_nothing_where_no_dock_floats() {
        let (mut tile, _) = harbour();
        for area in &mut tile.areas {
            for corner in &mut area.outline {
                corner.height_m = 3.0;
            }
        }
        assert!(dock_things(&tile).is_empty());
    }

    #[test]
    fn a_thing_taken_from_a_dock_and_put_down_on_it_floats_with_it() {
        let (mut tile, frame) = harbour();
        let before = dock_things(&tile);
        let was = before[3].thing;
        let place = |(east, north): Plan| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            GeoPoint::new(at.longitude_deg(), at.latitude_deg())
        };
        let (on_dock, ashore) = (place((0.3, 101.0)), place((0.0, -30.0)));
        let put = |at| Added {
            thing: MapThing::Fitting {
                kind: was.kind,
                like: was.number,
            },
            at,
            base_m: -33.0,
            facing_rad: 1.0,
        };
        tile.change(&Changes {
            lets: None,
            taken: vec![Taken {
                kind: TakenKind::Fitting(was.kind),
                at: was.point,
            }],
            added: vec![put(on_dock), put(ashore)],
            ..Changes::default()
        });
        let after = dock_things(&tile);
        assert_eq!(after.len(), before.len());
        assert!(after.iter().all(|it| it.thing.number != was.number));
        // The others keep their numbers.
        assert_eq!(after[3], before[4]);
        let moved = after.last().unwrap().thing;
        assert_eq!((moved.point, moved.base_m), (on_dock, 0.5));
        // What is ashore is one of the things that stand on the ground, and it alone.
        let mut things = Vec::new();
        tile.change_things(&mut things);
        assert_eq!(things.len(), 1);
        assert_eq!((things[0].point, things[0].base_m), (ashore, -33.0));
    }
}
