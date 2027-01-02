//! What stands on a playground, and where: slides, swings, climbing domes, seesaws and bars.
//!
//! Everybody who holds the same tile puts up the same things in the same places. What moves on
//! them, which is the seats of swings and the planks of seesaws, is no part of the mesh of the
//! tile: whoever runs the world sets it up by [`playthings`] and moves it.

use crate::car_park::{Laid, dot, each_area, left_of, point_at};
use crate::grounds::{DEEP_M, Kit, KitAt, PLAY_COLORS, STEEL, places_on, reach_of, seed_of};
use crate::paint::Plan;
use crate::tile::{BuiltTile, GeoPoint, PavedKind};
use ow_math::SeededRng;
use std::f64::consts::TAU;

/// How much room each thing on a playground has round its middle, in metres, and the most of
/// them there are.
const PLAY_ROOM_M: f64 = 3.6;
const MOST_TO_PLAY_ON: usize = 9;

/// How high the beam is that swings hang from, in metres over the ground.
pub const SWING_BEAM_M: f64 = 2.4;
/// How high the top of the seat of a swing at rest is over the ground, in metres.
pub const SWING_SEAT_M: f64 = 0.5;
/// How far to each side of the middle of its frame a swing hangs, in metres.
pub const SWING_ASIDE_M: f64 = 0.85;
/// How high the platform of a slide is, in metres.
pub const SLIDE_PLATFORM_M: f64 = 1.5;
/// How far from the middle of a slide the edges of its platform are, in metres.
pub const SLIDE_HALF_M: f64 = 0.75;
/// How high the roof over it begins, in metres: over the head of somebody grown up.
const SLIDE_ROOF_M: f64 = 3.75;
/// How far along the way of a slide its chute ends and how high over the ground it is there, in
/// metres.
pub const SLIDE_END_M: (f64, f64) = (SLIDE_HALF_M + 2.6, 0.3);
/// How far beyond the end of the chute the ledge under it goes, in metres.
pub const SLIDE_LEDGE_M: f64 = 0.4;
/// How many steps lead up to a slide and how deep each is, in metres.
const SLIDE_STEPS: u32 = 5;
const SLIDE_STEP_M: f64 = 0.28;
/// How far behind the middle of a slide its lowest step begins, in metres.
pub const SLIDE_FOOT_M: f64 = SLIDE_HALF_M + SLIDE_STEPS as f64 * SLIDE_STEP_M;
/// How high the plank of a seesaw lies on its trestle, in metres.
pub const SEESAW_PIVOT_M: f64 = 0.72;
/// How far from the middle of the plank each of its seats is, in metres.
pub const SEESAW_SEAT_M: f64 = 1.6;

/// One kind of thing to play on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlaythingKind {
    /// A platform with steps up to it from behind and a chute down from its front.
    Slide,
    /// Two swings side by side under a beam.
    Swings,
    /// A dome of bars.
    Dome,
    /// A plank on a trestle with a seat at each end.
    Seesaw,
    /// A ladder that lies on posts.
    Bars,
}

/// Something to play on, where it stands on a playground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plaything {
    /// What it is.
    pub kind: PlaythingKind,
    /// Where its middle is.
    pub point: GeoPoint,
    /// How high the ground is there by the outline of the playground, in metres above the
    /// ellipsoid.
    pub ground_m: f64,
    /// The compass direction it runs, in radians: that of the chute, the way a swing goes, or
    /// along the plank.
    pub heading_rad: f64,
    /// The colour of what is moved on it, as linear red, green, blue and alpha.
    pub color: [f32; 4],
}

/// Something to play on as it is laid out: where, which way, what, and its two colours.
type Stands = (Plan, Plan, PlaythingKind, [[f32; 4]; 2]);

/// What there is on a playground.
fn stands_on(laid: &Laid<'_>) -> Vec<Stands> {
    use PlaythingKind as Kind;
    let mut rng = SeededRng::new(seed_of(laid)).fork(1);
    let mut places = places_on(laid, PLAY_ROOM_M, &mut rng);
    if places.is_empty() {
        // A small one has the one thing it has room for.
        let (middle, _) = reach_of(laid);
        places.extend(laid.outline.holds(middle).then_some(middle));
    }
    let first = rng.index(2);
    let mut found = Vec::new();
    for (number, at) in places.into_iter().take(MOST_TO_PLAY_ON).enumerate() {
        let turns = rng.index(4);
        let along = (0..turns).fold(laid.along, |along, _| left_of(along));
        let colors = [(); 2].map(|()| PLAY_COLORS[rng.index(PLAY_COLORS.len())]);
        let kind = match (number + first) % 5 {
            0 => Kind::Slide,
            1 => Kind::Swings,
            2 => Kind::Dome,
            3 => Kind::Seesaw,
            _ => Kind::Bars,
        };
        found.push((at, along, kind, colors));
    }
    found
}

/// Puts up what stands still on a playground.
pub(crate) fn put_up_playground(laid: &Laid<'_>, kit_at: &mut KitAt<'_>) {
    for (at, along, kind, [one, other]) in stands_on(laid) {
        kit_at(at, along, &mut |kit| match kind {
            PlaythingKind::Slide => slide(kit, one, other),
            PlaythingKind::Swings => swings(kit, one),
            PlaythingKind::Dome => climbing_dome(kit, one),
            PlaythingKind::Seesaw => trestle(kit),
            PlaythingKind::Bars => bars(kit, one),
        });
    }
}

/// What there is to play on in a tile. A tile that is only seen from far off has nothing.
pub fn playthings(tile: &BuiltTile) -> Vec<Plaything> {
    let mut found = Vec::new();
    if !tile
        .areas
        .iter()
        .any(|area| area.kind == PavedKind::Playground)
    {
        return found;
    }
    each_area(tile, &mut |_, laid, frame| {
        if laid.area.kind != PavedKind::Playground {
            return;
        }
        let (height_m, rise) = laid.plane();
        for (at, along, kind, [one, _]) in stands_on(laid) {
            found.push(Plaything {
                kind,
                point: point_at(frame, at),
                ground_m: height_m + dot(rise, at),
                heading_rad: along.0.atan2(along.1),
                color: one,
            });
        }
    });
    found
}

/// A platform on posts with a roof, steps up one side and a slide down the other.
fn slide(kit: &mut Kit<'_>, one: [f32; 4], other: [f32; 4]) {
    let (half, floor, roof) = (SLIDE_HALF_M, SLIDE_PLATFORM_M, SLIDE_ROOF_M);
    for (along, left) in [(-half, -half), (half, -half), (half, half), (-half, half)] {
        kit.post((along, left), roof, 0.1, one);
    }
    kit.block((-half, -half, floor - 0.1), (half, half, floor), other);
    for left in [-half, half] {
        kit.bar(
            (-half, left, floor + 0.7),
            (half, left, floor + 0.7),
            0.06,
            one,
        );
        kit.bar(
            (-half, left, floor + 0.35),
            (half, left, floor + 0.35),
            0.06,
            one,
        );
    }
    let edge = half + 0.15;
    let peak = (0.0, 0.0, roof + 0.7);
    let rim = [(-edge, -edge), (edge, -edge), (edge, edge), (-edge, edge)];
    for (a, b) in rim.iter().zip(rim.iter().cycle().skip(1)) {
        let (a, b) = ((a.0, a.1, roof), (b.0, b.1, roof));
        kit.sheet([a, b, peak, peak], other);
    }
    // Steps, each a block down to the ground.
    let steps = SLIDE_STEPS;
    for step in 0..steps {
        let far = -half - f64::from(step + 1) * SLIDE_STEP_M;
        let up = floor - floor * f64::from(step + 1) / f64::from(steps + 1);
        kit.block((far, -0.45, -DEEP_M), (far + SLIDE_STEP_M, 0.45, up), STEEL);
    }
    // The slide, with a raised edge on each side.
    let (top, end) = ((half, floor), SLIDE_END_M);
    let chute = [
        (top.0, -0.3, top.1),
        (end.0, -0.3, end.1),
        (end.0, 0.3, end.1),
        (top.0, 0.3, top.1),
    ];
    kit.sheet(chute, other);
    for left in [-0.3, 0.3] {
        kit.bar(
            (top.0, left, top.1 + 0.1),
            (end.0, left, end.1 + 0.1),
            0.1,
            one,
        );
    }
    kit.block(
        (end.0 - 0.1, -0.3, -DEEP_M),
        (end.0 + SLIDE_LEDGE_M, 0.3, 0.28),
        other,
    );
}

/// The frame that two swings hang in.
fn swings(kit: &mut Kit<'_>, one: [f32; 4]) {
    let (half, high) = (1.9, SWING_BEAM_M);
    kit.bar((0.0, -half, high), (0.0, half, high), 0.1, one);
    for left in [-half, half] {
        for along in [-0.9, 0.9] {
            kit.bar((along, left, -0.1), (0.0, left, high), 0.08, one);
        }
    }
}

/// The rings of a dome of bars from the ground up: how far out each is and how high, in metres.
pub const DOME_RINGS_M: [(f64, f64); 4] = [(1.7, 0.0), (1.5, 0.75), (1.0, 1.3), (0.35, 1.6)];
/// How far the bars to swing along reach to each side of their middle, in metres.
pub const BARS_HALF_M: f64 = 1.8;
/// How far they reach to the left and to the right, in metres.
pub const BARS_ASIDE_M: f64 = 0.45;
/// How high they are, in metres.
pub const BARS_UP_M: f64 = 2.1;

/// A dome of bars.
fn climbing_dome(kit: &mut Kit<'_>, one: [f32; 4]) {
    let sides = 8_u32;
    let rings = DOME_RINGS_M;
    let on = |ring: (f64, f64), step: u32| {
        let (sin, cos) = (f64::from(step % sides) / f64::from(sides) * TAU).sin_cos();
        (ring.0 * cos, ring.0 * sin, ring.1)
    };
    for (index, ring) in rings.iter().enumerate() {
        for step in 0..sides {
            if index > 0 {
                kit.bar(on(*ring, step), on(*ring, step + 1), 0.045, one);
            }
            if let Some(above) = rings.get(index + 1) {
                kit.bar(on(*ring, step), on(*above, step), 0.045, one);
            }
        }
    }
}

/// What the plank of a seesaw lies on.
fn trestle(kit: &mut Kit<'_>) {
    kit.block(
        (-0.12, -0.25, -DEEP_M),
        (0.12, 0.25, SEESAW_PIVOT_M - 0.05),
        STEEL,
    );
}

/// A ladder that lies on posts, to swing along.
fn bars(kit: &mut Kit<'_>, one: [f32; 4]) {
    let (long, half, high) = (BARS_HALF_M, BARS_ASIDE_M, BARS_UP_M);
    for along in [-long, long] {
        for left in [-half, half] {
            kit.post((along, left), high, 0.08, one);
        }
        for rung in 1..5 {
            let up = f64::from(rung) * 0.42;
            kit.bar((along, -half, up), (along, half, up), 0.04, STEEL);
        }
    }
    for left in [-half, half] {
        kit.bar((-long, left, high), (long, left, high), 0.06, one);
    }
    for rung in 0..=10 {
        let along = -long + f64::from(rung) * long / 5.0;
        kit.bar((along, -half, high), (along, half, high), 0.035, STEEL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grounds::tests::with_ground;
    use ow_geo::Geodetic;

    #[test]
    fn what_moves_is_told_where_the_rest_of_it_stands() {
        let tile = with_ground(PavedKind::Playground, 30.0, 24.0);
        let found = playthings(&tile);
        assert_eq!(found, playthings(&tile));
        assert!(found.len() >= 5, "{found:?}");
        let mesh = crate::buildings_mesh(&tile);
        for kind in [
            PlaythingKind::Slide,
            PlaythingKind::Swings,
            PlaythingKind::Seesaw,
        ] {
            let thing = found.iter().find(|thing| thing.kind == kind).unwrap();
            assert!((thing.ground_m - 30.0).abs() < 0.1);
            let at = |up_m: f64| {
                let (north, east) = (thing.point.latitude_deg, thing.point.longitude_deg);
                Geodetic::from_degrees(north, east, thing.ground_m + up_m).to_ecef()
            };
            // Something of its frame is near the middle of each.
            let up_m = match kind {
                PlaythingKind::Swings => SWING_BEAM_M,
                PlaythingKind::Slide => SLIDE_PLATFORM_M,
                _ => SEESAW_PIVOT_M,
            };
            let near = mesh.positions.iter().map(|corner| {
                let corner = mesh.center + ow_math::Vec3::from_array(*corner).as_dvec3();
                corner.distance(at(up_m))
            });
            assert!(near.fold(f64::MAX, f64::min) < 2.0, "{kind:?}");
        }
        assert!(playthings(&with_ground(PavedKind::Tennis, 40.0, 20.0)).is_empty());
    }
}
