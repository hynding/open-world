//! What a street gathers over the years: gutters of concrete along its kerbs, drains in
//! them for the rain, the iron covers of what runs underneath, and darker asphalt where it
//! was dug up and filled in.
//!
//! The map has none of these. They are put where a street of its kind has them, and the same
//! street always has the same ones.

use crate::paint::Strip;
use crate::tile::RoadKind;
use ow_math::SeededRng;

/// How wide a gutter is, in metres.
const GUTTER_M: f64 = 0.38;
/// How far over the road's surface each lies, in metres: a filled trench, the asphalt round a
/// cover, and a cover. All are lower than paint.
const FILLED_OVER_M: f64 = 0.006;
const ROUND_OVER_M: f64 = 0.012;
const COVER_OVER_M: f64 = 0.018;
/// A gutter beside a strip to park on lies this far below the road's surface, in metres:
/// between that strip and the pavement.
pub(crate) const GUTTER_DROP_M: f64 = 0.03;
/// How far a drain's mouth is over the kerb it is cut in, in metres, how long it is along
/// the kerb, and how far it reaches into the gutter.
const MOUTH_OVER_M: f64 = 0.005;
const MOUTH_LONG_M: f64 = 2.1;
const MOUTH_INTO_GUTTER_M: f64 = 0.07;
/// The least and the most from one to the next along a road, in metres.
const DRAINS_EVERY_M: (f64, f64) = (70.0, 120.0);
const COVERS_EVERY_M: (f64, f64) = (35.0, 90.0);
const TRENCHES_EVERY_M: (f64, f64) = (30.0, 110.0);
/// How far a cover reaches from its middle, and how many strips it is drawn as.
pub(crate) const COVER_M: f64 = 0.35;
const COVER_STRIPS: usize = 9;
/// How far the asphalt that was laid round a cover reaches, in metres.
pub(crate) const ROUND_COVER_M: f64 = 0.55;
/// How long and how wide a filled trench is, in metres.
const TRENCH_LONG_M: (f64, f64) = (1.5, 14.0);
const TRENCH_WIDE_M: (f64, f64) = (0.6, 1.7);
/// The colours, as sRGB: a gutter's concrete, a drain's mouth, cast iron, and asphalt that is
/// newer than what is round it.
pub(crate) const GUTTER_COLOR: [u8; 3] = [160, 156, 148];
pub(crate) const MOUTH_COLOR: [u8; 3] = [22, 21, 20];
pub(crate) const IRON_COLOR: [u8; 3] = [58, 53, 49];
const FILLED_COLOR: [u8; 3] = [93, 93, 95];

/// Whether a street of a kind has any of it.
pub(crate) fn is_town_street(kind: RoadKind) -> bool {
    matches!(
        kind,
        RoadKind::Major | RoadKind::Minor | RoadKind::Residential
    )
}

/// The gutters of a road whose kerbs begin `kerb_m` metres from its line and whose surface
/// ends `half_m` metres from it.
pub(crate) fn gutters(kind: RoadKind, half_m: f64, kerb_m: f64) -> Vec<Strip> {
    if !is_town_street(kind) || half_m < GUTTER_M * 4.0 {
        return Vec::new();
    }
    let drop_m = if kerb_m > half_m {
        GUTTER_DROP_M
    } else {
        -FILLED_OVER_M
    };
    let gutter = Strip::slab(kerb_m - GUTTER_M, kerb_m, drop_m, GUTTER_COLOR);
    vec![gutter, gutter.across()]
}

/// Where something is along a road: the first within one gap of its start, and so on.
fn along(rng: &mut SeededRng, (least_m, most_m): (f64, f64), length_m: f64) -> Vec<f64> {
    let mut found = Vec::new();
    let mut at_m = rng.range(least_m * 0.2, most_m);
    while at_m < length_m {
        found.push(at_m);
        at_m += rng.range(least_m, most_m);
    }
    found
}

/// Where the drains of a street are, in metres along it.
fn drains(rng: &SeededRng, length_m: f64) -> Vec<f64> {
    along(&mut rng.fork(1), DRAINS_EVERY_M, length_m)
}

/// The number that says where things lie along a street, from what makes its first point
/// differ from others.
pub(crate) fn seed_of(first: f32) -> u64 {
    (f64::from(first) * 4e9) as u64
}

/// Where the drains of a street `length_m` metres long are, in metres along it, by the
/// [`variation`](crate::mesh::variation) of its first point.
pub(crate) fn drains_along(first: f32, length_m: f64) -> Vec<f64> {
    drains(&SeededRng::new(seed_of(first)), length_m)
}

/// How far to the left of a road's line the middle of some lane is, in metres.
fn lane_m(rng: &mut SeededRng, half_m: f64, (lanes, one_way): (usize, bool)) -> f64 {
    let lane = rng.index(lanes.max(1)) as f64 + 0.5;
    let share = lane / lanes.max(1) as f64;
    if one_way {
        half_m * (share * 2.0 - 1.0)
    } else if rng.next_f64() < 0.5 {
        half_m * share
    } else {
        -half_m * share
    }
}

/// Where the iron covers of a street are: how far along it and to the left of its line, in
/// metres.
fn covers(
    rng: &SeededRng,
    (half_m, length_m): (f64, f64),
    lanes: (usize, bool),
) -> Vec<(f64, f64)> {
    let mut rng = rng.fork(3);
    let places = along(&mut rng, COVERS_EVERY_M, length_m);
    let out = |along_m| (along_m, lane_m(&mut rng, half_m, lanes));
    places.into_iter().map(out).collect()
}

/// The same for the street whose first point makes the number `seed` ([`seed_of`]): only those
/// that lie on it with all of the asphalt round them, as [`worn`] draws them.
pub(crate) fn covers_along(
    (kind, seed): (RoadKind, u64),
    (half_m, length_m): (f64, f64),
    lanes: (usize, bool),
) -> Vec<(f64, f64)> {
    if !is_town_street(kind) {
        return Vec::new();
    }
    let mut found = covers(&SeededRng::new(seed), (half_m, length_m), lanes);
    found.retain(|(along_m, _)| {
        *along_m - ROUND_COVER_M > 0.0 && *along_m + ROUND_COVER_M < length_m
    });
    found
}

/// The drains, covers and filled trenches of a road `length_m` metres long with `lanes` lanes
/// each way, each strip with the stretch of the road it lies along. `kerb_m` is as for
/// [`gutters`] and `kerb_wide_m` is how wide the kerb is.
pub(crate) fn worn(
    (kind, seed): (RoadKind, u64),
    (half_m, length_m): (f64, f64),
    (lanes, one_way): (usize, bool),
    (kerb_m, kerb_wide_m): (f64, f64),
) -> Vec<Vec<(Strip, (f64, f64))>> {
    if !is_town_street(kind) {
        return Vec::new();
    }
    let mut found = Vec::new();
    let rng = SeededRng::new(seed);
    for middle_m in drains(&rng, length_m) {
        let mouth = Strip::slab(
            kerb_m - MOUTH_INTO_GUTTER_M,
            kerb_m + kerb_wide_m,
            crate::paint::PAVEMENT_DROP_M - MOUTH_OVER_M,
            MOUTH_COLOR,
        );
        let piece = (middle_m - MOUTH_LONG_M * 0.5, middle_m + MOUTH_LONG_M * 0.5);
        // The water of a crowned street runs to both sides.
        found.push(vec![(mouth, piece)]);
        found.push(vec![(mouth.across(), piece)]);
    }
    let lane_m = |rng: &mut SeededRng| lane_m(rng, half_m, (lanes, one_way));
    let mut trenches = rng.fork(2);
    for from_m in along(&mut trenches, TRENCHES_EVERY_M, length_m) {
        let middle_m = lane_m(&mut trenches);
        let half_wide_m = trenches.range(TRENCH_WIDE_M.0, TRENCH_WIDE_M.1) * 0.5;
        let long_m = trenches.range(TRENCH_LONG_M.0, TRENCH_LONG_M.1);
        let filled = Strip::slab(
            middle_m - half_wide_m,
            middle_m + half_wide_m,
            -FILLED_OVER_M,
            FILLED_COLOR,
        );
        found.push(vec![(filled, (from_m, from_m + long_m))]);
    }
    for (middle_m, out_m) in covers(&rng, (half_m, length_m), (lanes, one_way)) {
        let around = Strip::slab(
            out_m - ROUND_COVER_M,
            out_m + ROUND_COVER_M,
            -ROUND_OVER_M,
            FILLED_COLOR,
        );
        let mut cover = vec![(around, (middle_m - ROUND_COVER_M, middle_m + ROUND_COVER_M))];
        let wide_m = COVER_M * 2.0 / COVER_STRIPS as f64;
        for strip in 0..COVER_STRIPS {
            let from_m = strip as f64 * wide_m - COVER_M;
            let aside_m = from_m + wide_m * 0.5;
            let half_long_m = (COVER_M * COVER_M - aside_m * aside_m).max(0.0).sqrt();
            let iron = Strip::slab(
                out_m + from_m,
                out_m + from_m + wide_m,
                -COVER_OVER_M,
                IRON_COLOR,
            );
            cover.push((iron, (middle_m - half_long_m, middle_m + half_long_m)));
        }
        found.push(cover);
    }
    // All of a thing is on the road, or none.
    found.retain(|thing| {
        thing
            .iter()
            .all(|(_, (from_m, to_m))| *from_m > 0.0 && *to_m < length_m)
    });
    found
}
