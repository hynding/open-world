//! The wheeled bins people put out at the kerb on the morning they are emptied.
//!
//! Two stand before each house on a residential street, in a gap between the places where
//! cars park, so that the truck that empties them can reach them. Everybody who holds the
//! same tile finds the same places. Whether they are out is not for this crate to say.

use crate::entrance::{HouseDoor, house_doors};
use crate::fittings::nearest;
use crate::paint::{PARKING_M, laid_over_m};
use crate::parking::{CLEAR_OF_ENDS_M, EVERY_M, PARKED_CAR_M};
use crate::street_room::StreetRoom;
use crate::tile::{BuiltTile, GeoPoint, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};
use std::collections::BTreeSet;

/// The width, the depth and the height of a wheeled bin, in metres.
pub const WHEELED_BIN_M: (f64, f64, f64) = (0.58, 0.72, 1.08);
/// How far apart the middles of the two bins of a house are, in metres.
pub const BINS_APART_M: f64 = 0.76;
/// How far a house may be from the edge of its street to put bins out on it, in metres.
const HOUSE_WITHIN_M: f64 = 30.0;
/// How far along the street from before their door people may take their bins, in metres.
const CARRIED_M: f64 = 12.0;
/// How far the middle of a bin is from the outer edge of the strip where cars park, in
/// metres.
const FROM_KERB_M: f64 = 0.45;
/// The room a bin needs to other roads and to trunks, in metres.
const CLEAR_OF_ROADS_M: f64 = 1.0;
const CLEAR_OF_TREES_M: f64 = 0.9;

/// The two bins of a house at the kerb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KerbBins {
    /// The number of the house among the buildings of its tile.
    pub building: u32,
    /// A number that is the same wherever the house is looked at from.
    pub seed: u64,
    /// The place in the middle between the two.
    pub point: GeoPoint,
    /// The height of the street there as it is drawn, in metres above the ellipsoid.
    pub base_m: f32,
    /// The compass direction their fronts look, across the street, in radians.
    pub faces_rad: f64,
}

/// A stretch of a street with the metres of it that come before.
struct Stretch {
    from: (f64, f64),
    way: (f64, f64),
    long_m: f64,
    before_m: f64,
    /// Which of the road's it is.
    number: usize,
}

/// Where the houses of a tile put their bins out. A tile too coarse to have its doors drawn
/// has none.
pub fn kerb_bins(tile: &BuiltTile) -> Vec<KerbBins> {
    kerb_bins_before(tile, &house_doors(tile))
}

/// [`kerb_bins`] of a tile whose [`house_doors`] are known, for it takes a while to find those.
pub fn kerb_bins_before(tile: &BuiltTile, doors: &[HouseDoor]) -> Vec<KerbBins> {
    kerb_bins_in(tile, doors, &StreetRoom::default())
}

/// [`kerb_bins_before`], with what is known of the streets of the tile.
pub fn kerb_bins_in(tile: &BuiltTile, doors: &[HouseDoor], room: &StreetRoom) -> Vec<KerbBins> {
    if doors.is_empty() {
        return Vec::new();
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let clear = room.clear(tile);
    let mut taken: BTreeSet<(usize, bool, i64)> = BTreeSet::new();
    let mut found = Vec::new();
    for door in doors {
        let at = local(door.point);
        let is_street = |kind| kind == RoadKind::Residential;
        let Some(near) = nearest(tile, door.point, &local, HOUSE_WITHIN_M, is_street) else {
            continue;
        };
        let Some(road) = tile.roads.get(near.number) else {
            continue;
        };
        let mut stretches: Vec<Stretch> = Vec::new();
        let mut long_m = 0.0;
        for (number, pair) in road.points.windows(2).enumerate() {
            let [a, b] = pair else { continue };
            let (from, to) = (local(a.point), local(b.point));
            let this_m = hypot(to.0 - from.0, to.1 - from.1);
            if this_m <= 0.0 {
                continue;
            }
            stretches.push(Stretch {
                from,
                way: ((to.0 - from.0) / this_m, (to.1 - from.1) / this_m),
                long_m: this_m,
                before_m: long_m,
                number,
            });
            long_m += this_m;
        }
        // Where along the street the door is, and on which side of it.
        let beside = stretches.iter().map(|stretch| {
            let off = (at.0 - stretch.from.0, at.1 - stretch.from.1);
            let along_m =
                (off.0 * stretch.way.0 + off.1 * stretch.way.1).clamp(0.0, stretch.long_m);
            let away = (
                off.0 - stretch.way.0 * along_m,
                off.1 - stretch.way.1 * along_m,
            );
            let is_right = away.0 * stretch.way.1 - away.1 * stretch.way.0 > 0.0;
            (stretch.before_m + along_m, is_right, hypot(away.0, away.1))
        });
        let Some((along_m, is_right, _)) = beside.min_by(|a, b| a.2.total_cmp(&b.2)) else {
            continue;
        };
        // The gaps between one place to park and the next.
        let first_m = CLEAR_OF_ENDS_M + (PARKED_CAR_M.0 + EVERY_M) * 0.5;
        let gap = ((along_m - first_m) / EVERY_M).round() as i64;
        let place = |gap: i64| {
            let gap_m = first_m + gap as f64 * EVERY_M;
            let is_there = gap >= 0
                && gap_m < long_m - first_m
                && (gap_m - along_m).abs() < CARRIED_M
                && !taken.contains(&(near.number, is_right, gap));
            if !is_there {
                return None;
            }
            let stretch = stretches
                .iter()
                .find(|stretch| gap_m <= stretch.before_m + stretch.long_m)?;
            let on_m = gap_m - stretch.before_m;
            let side = if is_right { 1.0 } else { -1.0 };
            let out = (stretch.way.1 * side, -stretch.way.0 * side);
            let out_m = f64::from(road.width_m) * 0.5 + PARKING_M - FROM_KERB_M;
            let at = (
                stretch.from.0 + stretch.way.0 * on_m + out.0 * out_m,
                stretch.from.1 + stretch.way.1 * on_m + out.1 * out_m,
            );
            clear
                .with_room(at, Some(near.number), CLEAR_OF_ROADS_M, CLEAR_OF_TREES_M)
                .then(|| {
                    let share = on_m / stretch.long_m;
                    let surface_m = road.surface_m(stretch.number, share, -side * out_m);
                    let laid_m = laid_over_m(road, out_m).unwrap_or(0.0);
                    (at, out, (surface_m + laid_m) as f32)
                })
        };
        let Some((gap, (at, out, height_m))) = [gap, gap + 1, gap - 1]
            .into_iter()
            .find_map(|gap| place(gap).map(|found| (gap, found)))
        else {
            continue;
        };
        taken.insert((near.number, is_right, gap));
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        let whole = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
        let (east, north) = (door.point.longitude_deg, door.point.latitude_deg);
        found.push(KerbBins {
            building: door.building,
            seed: SeededRng::new(whole(east).rotate_left(32) ^ whole(north)).next_u64(),
            point: GeoPoint::new(
                foot.longitude_rad.to_degrees(),
                foot.latitude_rad.to_degrees(),
            ),
            base_m: height_m,
            faces_rad: (-out.0).atan2(-out.1),
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use crate::{ParkingRoom, parking_places};

    #[test]
    fn a_house_puts_its_bins_out_before_it_between_two_places_to_park() {
        let tile = street();
        let bins = kerb_bins(&tile);
        assert_eq!(bins.len(), 1);
        let door = house_doors(&tile)[0];
        let place = |point: GeoPoint| {
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef()
        };
        let away_m = place(door.point).distance(place(bins[0].point));
        assert!(
            (1.0..HOUSE_WITHIN_M + CARRIED_M).contains(&away_m),
            "{away_m}"
        );
        // The house is north of the street, so its bins look south over it.
        assert!(bins[0].faces_rad.cos() < -0.99, "{bins:?}");
        for parked in parking_places(&tile, &ParkingRoom::new(&tile), |_| true) {
            let apart_m = place(parked.point).distance(place(bins[0].point));
            let needs_m = PARKED_CAR_M.0 * 0.5 + (BINS_APART_M + WHEELED_BIN_M.0) * 0.5;
            assert!(apart_m > needs_m, "{apart_m} {needs_m}");
        }
        assert_eq!(kerb_bins(&tile), bins);
        let mut coarse = tile;
        coarse.id = coarse.id.parent().unwrap();
        assert!(kerb_bins(&coarse).is_empty());
    }
}
