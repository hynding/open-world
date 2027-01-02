//! The numbers of houses, over their front doors and on the letter boxes some have at the kerb.
//!
//! The map does not say which number a house has. It is worked out from where the house is, so
//! that numbers grow along a street, are even on one side and odd on the other, and are the
//! same for everybody.

use crate::approach::number_places;
use crate::collection::{KerbBins, kerb_bins_before};
use crate::entrance::{HouseDoor, house_doors};
use crate::fittings::nearest;
use crate::lettering::letters;
use crate::mesh::{BuiltMesh, Site, linear, variation};
use crate::paint::{Plan, pavement};
use crate::tile::{BuiltTile, GeoPoint, RoadKind};
use ow_geo::Geodetic;
use ow_math::{DVec3, hypot};
use std::collections::BTreeMap;

/// Where the numbers of streets begin: a corner off the coast of Santa Monica, in degrees
/// east and north.
const FROM_DEG: (f64, f64) = (-118.53, 33.99);
/// A way, east and north, that no usual street crosses squarely: numbers grow with it.
const INLAND: (f64, f64) = (0.38, 0.92);
/// How far a house may be from the edge of its street to have a number, in metres.
const WITHIN_M: f64 = 60.0;
/// How many numbers there are to a metre of street, and the first.
const PER_M: f64 = 0.75;
const FIRST: f64 = 100.0;

/// How high the plate over a door is, how much wider than its digits, how high those are, and
/// how far the plate's lower edge is over the step, in metres.
const PLATE_M: (f64, f64, f64, f64) = (0.24, 0.14, 0.15, 2.3);
/// How far it stands out of the wall, and its digits out of it, in metres.
const PLATE_OUT_M: f64 = 0.05;
const DIGITS_OUT_M: f64 = 0.012;

/// The share of the houses with a place for their bins at the kerb that have a letter box
/// there. The others have a slot in the door.
const SHARE: f32 = 0.4;
/// How far such a box is from the middle of the place for the bins: away from the street, and
/// to the side, in metres.
const BOX_AT_M: (f64, f64) = (0.75, 1.0);
/// The width, the depth and the height of the sides of a letter box, the height of its floor
/// over the ground, and the width of its post, in metres.
const BOX_M: (f64, f64, f64) = (0.18, 0.48, 0.14);
const BOX_UP_M: f64 = 1.0;
const POST_M: f64 = 0.09;
/// How far the post goes into the ground, for the ground may fall behind the kerb, in metres.
const SUNK_M: f64 = 0.3;
/// The corners of its round top from one side to the other.
const TOP_STEPS: usize = 5;
/// How far from a door or a letter box whoever brings the mail stands, in metres.
const STANDS_M: f64 = 0.75;
/// The height of the digits on its sides, in metres.
const BOX_DIGITS_M: f64 = 0.09;

const PLATE_COLOR: [u8; 3] = [38, 40, 44];
const PLATE_DIGITS: [u8; 3] = [240, 236, 224];
const POST_COLOR: [u8; 3] = [112, 86, 62];
const FLAG_COLOR: [u8; 3] = [190, 36, 30];
/// The colours of letter boxes, each with that of the digits on it.
const BOX_COLORS: [([u8; 3], [u8; 3]); 4] = [
    ([32, 34, 36], [236, 234, 226]),
    ([228, 228, 222], [40, 42, 46]),
    ([150, 156, 160], [30, 32, 36]),
    ([44, 78, 60], [238, 232, 210]),
];

/// The numbers of the houses of a tile in their streets, by the place of each among the
/// buildings of the tile: even on the side to the left of the way they grow, and odd on the
/// other. A house with no street near has none, and nor have those of a coarse tile.
pub fn house_numbers(tile: &BuiltTile) -> BTreeMap<u32, u32> {
    numbers_of(tile, &house_doors(tile))
}

fn numbers_of(tile: &BuiltTile, doors: &[HouseDoor]) -> BTreeMap<u32, u32> {
    let Some(flat) = Flat::of(tile) else {
        return BTreeMap::new();
    };
    let addresses = doors.iter().filter_map(|door| flat.address(tile, door));
    addresses
        .map(|address| (address.building, address.number))
        .collect()
}

/// Where a house is in its street.
struct Address {
    /// The numbers of the house and of its road in the tile.
    building: u32,
    road: usize,
    number: u32,
    /// Whether it is on the side to the left of the way the numbers grow.
    is_left: bool,
    /// How far along the road it is that way, in metres.
    on_m: f64,
    /// The middle of the pavement before it.
    pavement: (f64, f64),
    /// The height of the road there, in metres above the ellipsoid.
    road_m: f64,
}

/// The ground of a tile as metres east and north of a place in it.
struct Flat {
    here: Site,
    /// How far that place is from where numbers begin.
    from_m: (f64, f64),
}

impl Flat {
    fn of(tile: &BuiltTile) -> Option<Self> {
        let from = tile.roads.first()?.points.first()?.point;
        let site = Site::at(GeoPoint::new(FROM_DEG.0, FROM_DEG.1), 0.0);
        let (east_m, north_m, _) = site.local(from, 0.0);
        Some(Self {
            here: Site::at(from, 0.0),
            from_m: (east_m, north_m),
        })
    }

    fn local(&self, point: GeoPoint) -> (f64, f64) {
        let (east, north, _) = self.here.local(point, 0.0);
        (east, north)
    }

    fn point(&self, (east, north): (f64, f64)) -> GeoPoint {
        let at = Geodetic::from_ecef(self.here.world(east, north, 0.0));
        GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
    }

    fn line(&self, tile: &BuiltTile, road: usize) -> Option<Vec<(f64, f64)>> {
        let road = tile.roads.get(road)?;
        Some(road.points.iter().map(|at| self.local(at.point)).collect())
    }

    /// How far along a road a place is the way its numbers grow, with that way, where the
    /// road starts, and a metre of it, east and north.
    fn on_road(&self, line: &[(f64, f64)], at: (f64, f64)) -> Option<(f64, Plan, Plan)> {
        let (first, last) = (*line.first()?, *line.last()?);
        let (grows, is_turned) = grows(first, last);
        let (along_m, long_m) = along(line, at);
        Some(if is_turned {
            (long_m - along_m, last, grows)
        } else {
            (along_m, first, grows)
        })
    }

    fn address(&self, tile: &BuiltTile, door: &HouseDoor) -> Option<Address> {
        let has_houses = |kind| {
            matches!(
                kind,
                RoadKind::Residential | RoadKind::Minor | RoadKind::Major
            )
        };
        let local = |point: GeoPoint| self.local(point);
        let near = nearest(tile, door.point, &local, WITHIN_M, has_houses)?;
        let line = self.line(tile, near.number)?;
        let (on_m, start, grows) = self.on_road(&line, near.foot)?;
        let before_m = (self.from_m.0 + start.0) * grows.0 + (self.from_m.1 + start.1) * grows.1;
        let pairs = (((before_m + on_m).abs() * PER_M + FIRST) * 0.5).floor() as u32;
        let is_left = grows.0 * near.side.1 - grows.1 * near.side.0 > 0.0;
        let road = tile.roads.get(near.number)?;
        let (wide_m, begins_m) = pavement(road.kind)?;
        let out_m = f64::from(road.width_m) * 0.5 + begins_m + wide_m * 0.5;
        Some(Address {
            building: door.building,
            road: near.number,
            number: pairs * 2 + u32::from(!is_left),
            is_left,
            on_m,
            road_m: f64::from(near.edge_m()),
            pavement: (
                near.foot.0 + near.side.0 * out_m,
                near.foot.1 + near.side.1 * out_m,
            ),
        })
    }
}

/// A place where the mail of a house is left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MailStop {
    /// The number of its road among those of the tile.
    pub road: u32,
    /// The number of the house in its street.
    pub number: u32,
    /// The pavement before the house.
    pub gate: GeoPoint,
    /// The height of the road there, in metres above the ellipsoid.
    pub road_m: f64,
    /// Where whoever brings the mail stands: before the front door, or at the letter box at
    /// the kerb.
    pub at: GeoPoint,
    /// The compass direction they look there, in radians.
    pub looks_rad: f64,
    /// Whether that is at a letter box at the kerb.
    pub is_at_kerb: bool,
}

/// Where the mail of a tile's houses is left, road by road: up one side the way the numbers
/// grow, and down the other.
pub fn mail_stops(tile: &BuiltTile) -> Vec<MailStop> {
    let doors = house_doors(tile);
    let bins = kerb_bins_before(tile, &doors);
    mail_stops_before(tile, &doors, &bins)
}

/// [`mail_stops`] of a tile whose [`house_doors`] and the [`kerb_bins_before`] them are known,
/// for it takes a while to find those.
pub fn mail_stops_before(
    tile: &BuiltTile,
    doors: &[HouseDoor],
    bins: &[KerbBins],
) -> Vec<MailStop> {
    let Some(flat) = Flat::of(tile) else {
        return Vec::new();
    };
    let boxes: BTreeMap<u32, &KerbBins> = with_letter_boxes(bins)
        .map(|(bins, _)| (bins.building, bins))
        .collect();
    let mut stops: Vec<((usize, bool, i64), MailStop)> = doors
        .iter()
        .filter_map(|door| {
            let address = flat.address(tile, door)?;
            let mut on_m = address.on_m;
            let at_kerb = boxes.get(&door.building).and_then(|bins| {
                let face = Facing::new(bins.point, 0.0, bins.faces_rad);
                let (back_m, aside_m) = BOX_AT_M;
                let at = Geodetic::from_ecef(face.at(aside_m, 0.0, -back_m - STANDS_M));
                let at = GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees());
                let line = flat.line(tile, address.road)?;
                on_m = flat.on_road(&line, flat.local(at))?.0;
                Some((at, at, bins.faces_rad))
            });
            let is_at_kerb = at_kerb.is_some();
            let (gate, at, looks_rad) = at_kerb.unwrap_or_else(|| {
                let door_at = flat.local(door.point);
                let (east, north) = (door.outward_rad.sin(), door.outward_rad.cos());
                let at = (door_at.0 + east * STANDS_M, door_at.1 + north * STANDS_M);
                let looks_rad = door.outward_rad + std::f64::consts::PI;
                (flat.point(address.pavement), flat.point(at), looks_rad)
            });
            let on_cm = (on_m * 100.0) as i64;
            let order = if address.is_left { on_cm } else { -on_cm };
            let stop = MailStop {
                road: address.road as u32,
                number: address.number,
                gate,
                road_m: address.road_m,
                at,
                looks_rad,
                is_at_kerb,
            };
            Some(((address.road, !address.is_left, order), stop))
        })
        .collect();
    stops.sort_by_key(|(order, _)| *order);
    stops.into_iter().map(|(_, stop)| stop).collect()
}

/// The places for bins that have a letter box beside them, each with a number from 0 to 1
/// for how it looks.
fn with_letter_boxes(bins: &[KerbBins]) -> impl Iterator<Item = (&KerbBins, f32)> {
    bins.iter().filter_map(|bins| {
        let drawn = variation(bins.point);
        (drawn < SHARE).then_some((bins, drawn / SHARE))
    })
}

/// The way numbers grow on a street between two places, as one of the eight chief points of
/// the compass, a metre long, and whether that is against the way it is drawn. A street of
/// many pieces so has numbers that go on from one to the next.
fn grows(first: (f64, f64), last: (f64, f64)) -> ((f64, f64), bool) {
    let eighth = std::f64::consts::FRAC_PI_4;
    let toward_rad = (last.0 - first.0).atan2(last.1 - first.1);
    let chief_rad = (toward_rad / eighth).round() * eighth;
    let way = (chief_rad.sin(), chief_rad.cos());
    let is_turned = way.0 * INLAND.0 + way.1 * INLAND.1 < 0.0;
    if is_turned {
        ((-way.0, -way.1), true)
    } else {
        (way, false)
    }
}

/// How far along a line the place on it nearest to another is, and how long the line is, in
/// metres.
fn along(line: &[(f64, f64)], at: (f64, f64)) -> (f64, f64) {
    let (mut best, mut before_m) = ((f64::MAX, 0.0), 0.0);
    for pair in line.windows(2) {
        let [a, b] = pair else { continue };
        let way = (b.0 - a.0, b.1 - a.1);
        let this_m = hypot(way.0, way.1);
        if this_m <= 0.0 {
            continue;
        }
        let off = (at.0 - a.0, at.1 - a.1);
        let on_m = ((off.0 * way.0 + off.1 * way.1) / this_m).clamp(0.0, this_m);
        let share = on_m / this_m;
        let away_m = hypot(off.0 - way.0 * share, off.1 - way.1 * share);
        if away_m < best.0 {
            best = (away_m, before_m + on_m);
        }
        before_m += this_m;
    }
    (best.1, before_m)
}

/// Adds the plates with the numbers of a tile's houses and the letter boxes at the kerb.
/// `lost_walls` names the wall sections knocked out of a building, one bit each, and such a
/// house, or one whose door stands open, has no plate.
pub fn add_house_numbers(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    let doors = house_doors(tile);
    if doors.is_empty() {
        return;
    }
    let numbers = numbers_of(tile, &doors);
    let places = number_places(tile);
    for door in doors.iter().filter(|door| lost_walls(door.building) == 0) {
        if let Some(number) = numbers.get(&door.building) {
            let porch = places.get(&door.building).and_then(|(over_m, out_m)| {
                let house = tile.buildings.get(door.building as usize)?;
                Some((f64::from(house.base_m) + over_m, *out_m))
            });
            add_plate(mesh, door, *number, porch);
        }
    }
    for (bins, drawn) in with_letter_boxes(&kerb_bins_before(tile, &doors)) {
        if let Some(number) = numbers.get(&bins.building) {
            add_letter_box(mesh, bins, *number, drawn);
        }
    }
    mesh.bare_from_here();
}

/// A place by a thing that faces somewhere: metres to the right of whoever looks at its face,
/// up, and out of its face.
struct Facing {
    site: Site,
    out: (f64, f64),
}

impl Facing {
    fn new(point: GeoPoint, height_m: f64, faces_rad: f64) -> Self {
        Self {
            site: Site::at(point, height_m),
            out: (faces_rad.sin(), faces_rad.cos()),
        }
    }

    fn at(&self, right: f64, up: f64, out: f64) -> DVec3 {
        let (east, north) = self.out;
        self.site
            .world(east * out - north * right, north * out + east * right, up)
    }
}

/// Adds the plate over a door, or where `porch_m` says: how high its middle is, in metres above
/// the ellipsoid, and how far out from the wall it is.
fn add_plate(mesh: &mut BuiltMesh, door: &HouseDoor, number: u32, porch_m: Option<Plan>) {
    let face = Facing::new(door.point, door.step_m, door.outward_rad);
    let (high_m, wider_m, digits_m, over_m) = PLATE_M;
    let (up_m, before_m) = match porch_m {
        Some((middle_m, out_m)) => (middle_m - door.step_m - high_m * 0.5, out_m),
        None => (over_m, 0.0),
    };
    let (strokes, long_m) = letters(&number.to_string(), digits_m, 1.0);
    let half_m = (long_m + wider_m) * 0.5;
    let at = |right: f64, up: f64, out: f64| face.at(right, up, before_m + out);
    let sides = (-half_m, half_m, up_m, up_m + high_m);
    let color = linear(PLATE_COLOR, 1.0);
    crate::entrance::add_block(mesh, &at, sides, PLATE_OUT_M, true, color);
    let foot_m = up_m + (high_m - digits_m) * 0.5;
    for stroke in strokes {
        let out_m = PLATE_OUT_M + DIGITS_OUT_M;
        let corners = stroke.map(|(across, up)| at(across, foot_m + up, out_m));
        mesh.quad(corners, linear(PLATE_DIGITS, 1.0));
    }
}

/// Adds the letter box of the house whose bins go beside it. `drawn`, 0 to 1, says how it looks.
fn add_letter_box(mesh: &mut BuiltMesh, bins: &KerbBins, number: u32, drawn: f32) {
    let which = (drawn * BOX_COLORS.len() as f32) as usize;
    let Some((color, digits)) = BOX_COLORS.get(which.min(BOX_COLORS.len() - 1)) else {
        return;
    };
    let face = Facing::new(bins.point, f64::from(bins.base_m), bins.faces_rad);
    let (back_m, aside_m) = BOX_AT_M;
    // To the right, up and toward the street from the foot of its post.
    let at = |right: f64, up: f64, out: f64| face.at(aside_m + right, up, out - back_m);
    let (wide_m, deep_m, high_m) = BOX_M;
    let (half_m, half_deep_m, half_post_m) = (wide_m * 0.5, deep_m * 0.5, POST_M * 0.5);
    let post = linear(POST_COLOR, 1.0);
    for turn in 0..4 {
        let corner = |quarter: i32| match quarter % 4 {
            0 => (-half_post_m, half_post_m),
            1 => (half_post_m, half_post_m),
            2 => (half_post_m, -half_post_m),
            _ => (-half_post_m, -half_post_m),
        };
        let (a, b) = (corner(turn), corner(turn + 1));
        let corners = [(a, -SUNK_M), (b, -SUNK_M), (b, BOX_UP_M), (a, BOX_UP_M)];
        mesh.quad(corners.map(|((right, out), up)| at(right, up, out)), post);
    }
    // Its outline as seen from the street, anticlockwise: a floor, two sides and a round top.
    let mut outline = vec![(-half_m, BOX_UP_M), (half_m, BOX_UP_M)];
    outline.extend((0..=TOP_STEPS).map(|step| {
        let turn = step as f64 / TOP_STEPS as f64 * std::f64::consts::PI;
        (turn.cos() * half_m, BOX_UP_M + high_m + turn.sin() * half_m)
    }));
    let color = linear(*color, 1.0);
    let front = |(right, up): (f64, f64)| at(right, up, half_deep_m);
    let back = |(right, up): (f64, f64)| at(right, up, -half_deep_m);
    for (index, a) in outline.iter().enumerate() {
        let Some(b) = outline.get((index + 1) % outline.len()) else {
            continue;
        };
        mesh.quad([front(*b), front(*a), back(*a), back(*b)], color);
        // The first corner begins the two ends.
        if let (Some(first), true) = (outline.first(), index > 0 && index + 1 < outline.len()) {
            mesh.triangle([front(*first), front(*a), front(*b)], color);
            mesh.triangle([back(*first), back(*b), back(*a)], color);
        }
    }
    // The number on both sides, read from left to right by whoever stands there.
    let (strokes, _) = letters(&number.to_string(), BOX_DIGITS_M, deep_m * 0.8);
    let foot_m = BOX_UP_M + (high_m - BOX_DIGITS_M) * 0.5 + 0.02;
    for side in [1.0, -1.0] {
        for stroke in &strokes {
            let corners = stroke.map(|(across, up)| {
                at(side * (half_m + DIGITS_OUT_M), foot_m + up, -side * across)
            });
            mesh.quad(corners, linear(*digits, 1.0));
        }
    }
    // The flag that says that there is something to take along, up on some.
    let out_m = half_m + DIGITS_OUT_M * 2.0;
    let is_up = bins.seed.is_multiple_of(3);
    let flag = if is_up {
        [(-0.02, 0.1), (0.02, 0.1), (0.02, 0.34), (-0.02, 0.34)]
    } else {
        [(-0.02, 0.17), (0.2, 0.17), (0.2, 0.21), (-0.02, 0.21)]
    };
    let red = linear(FLAG_COLOR, 1.0);
    let on_side = |(across, up): (f64, f64)| at(out_m, BOX_UP_M + up, -(across - 0.17));
    let corners = flag.map(on_side);
    mesh.quad(corners, red);
    let [a, b, c, d] = corners;
    mesh.quad([d, c, b, a], red);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use ow_math::Vec3;

    #[test]
    fn numbers_grow_along_a_street_with_the_even_ones_on_one_side() {
        let tile = street();
        let door = house_doors(&tile)[0];
        let number = |tile: &BuiltTile, east_m: f64, north_m: f64| {
            let mut door = door;
            door.point.longitude_deg += east_m / 92_300.0;
            door.point.latitude_deg += north_m / 110_900.0;
            numbers_of(tile, &[door])[&door.building]
        };
        assert_eq!(
            house_numbers(&tile)[&door.building],
            number(&tile, 0.0, 0.0)
        );
        // The street runs to the east, and the house is north of it.
        let row: Vec<u32> = (0..4)
            .map(|house| number(&tile, f64::from(house) * 8.0, 0.0))
            .collect();
        assert!(row.iter().all(|number| (100..10_000).contains(number)));
        assert!(row.is_sorted_by(|a, b| a < b), "{row:?}");
        assert!(row.iter().all(|number| number % 2 == 0), "{row:?}");
        assert_eq!(number(&tile, 0.0, -50.0) % 2, 1);
        // They are the same whichever way the street is drawn.
        let mut turned = tile;
        for road in &mut turned.roads {
            road.points.reverse();
        }
        let again: Vec<u32> = (0..4)
            .map(|house| number(&turned, f64::from(house) * 8.0, 0.0))
            .collect();
        for (one, other) in row.iter().zip(&again) {
            assert!(one.abs_diff(*other) <= 2, "{row:?} {again:?}");
        }
    }

    #[test]
    fn mail_goes_up_one_side_of_a_street_and_down_the_other() {
        let tile = street();
        let stops = mail_stops(&tile);
        assert_eq!(stops.len(), house_doors(&tile).len());
        let place = |point: GeoPoint| {
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef()
        };
        for stop in &stops {
            let away_m = place(stop.gate).distance(place(stop.at));
            assert_eq!(stop.is_at_kerb, away_m < 1e-6, "{stop:?}");
            assert!(away_m < WITHIN_M + 10.0, "{stop:?}");
        }
        for pair in stops.windows(2) {
            let (a, b) = (pair[0].number, pair[1].number);
            let same = pair[0].road == pair[1].road && a % 2 == b % 2;
            assert!(!same || (a % 2 == 0) == (a <= b), "{pair:?}");
        }
    }

    #[test]
    fn a_house_has_its_number_over_the_door_and_none_on_a_broken_wall() {
        let tile = street();
        let door = house_doors(&tile)[0];
        let mut mesh = BuiltMesh::new(&tile);
        add_house_numbers(&mut mesh, &tile, &|_| 0);
        let heights = |mesh: &BuiltMesh| -> Vec<f64> {
            mesh.positions
                .iter()
                .map(|at| Geodetic::from_ecef(mesh.center + Vec3::from_array(*at).as_dvec3()))
                .map(|at| at.height_m - door.step_m)
                .collect()
        };
        let over = |up_m: &f64| (2.1..2.7).contains(up_m);
        assert!(heights(&mesh).iter().filter(|up| over(up)).count() > 60);
        let mut broken = BuiltMesh::new(&tile);
        add_house_numbers(&mut broken, &tile, &|_| 1);
        assert_eq!(heights(&broken).iter().filter(|up| over(up)).count(), 0);
    }

    #[test]
    fn a_letter_box_stands_on_its_post_with_every_side_looking_out() {
        let tile = street();
        let bins = crate::kerb_bins(&tile)[0];
        for drawn in [0.0, 0.5, 1.0] {
            let mut mesh = BuiltMesh::new(&tile);
            add_letter_box(&mut mesh, &bins, 1437, drawn);
            let up = Geodetic::from_degrees(bins.point.latitude_deg, bins.point.longitude_deg, 0.0);
            assert!(mesh.triangle_count() > 40);
            for at in &mesh.positions {
                let at = Geodetic::from_ecef(mesh.center + Vec3::from_array(*at).as_dvec3());
                let over_m = at.height_m - f64::from(bins.base_m);
                assert!((-SUNK_M - 0.01..1.5).contains(&over_m), "{over_m}");
                let away_m = at.to_ecef().distance(
                    Geodetic {
                        height_m: at.height_m,
                        ..up
                    }
                    .to_ecef(),
                );
                assert!((0.6..1.7).contains(&away_m), "{away_m}");
            }
        }
    }
}
