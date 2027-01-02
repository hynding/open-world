//! Courtyards: open ground that a building stands round.
//!
//! A building has one outline, and a court is a bay of it: the outline goes in from the outer
//! wall along one side of a cut, round the court and back out along the other side. So whoever
//! asks for the floor of a building, for what is inside it or for its walls has the court right
//! without knowing of it.
//!
//! The cut is a way in where there is one, as wide as it is walked or driven through, with the
//! building going on over it. Otherwise it is a seam too narrow to see, and nothing is there.

use crate::mesh::{BuiltMesh, Site};
use crate::paint::Plan;
use crate::tile::{Building, GeoPoint};
use ow_math::hypot;
use ow_math::polygon::{holds_point, signed_area_m2, triangulate};
use std::borrow::Cow;

/// A court of a building: where its outline is cut open to go round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Court {
    /// The wall that leads in along the cut, counted from 0 as the corners are stored, which
    /// run counter-clockwise.
    pub into: u16,
    /// The wall that leads out again along its other side.
    pub out: u16,
    /// How high the way in is open, in metres above the building's base. 0 if there is none and
    /// the cut is only a seam.
    pub way_m: f32,
}

/// How far apart the two sides of a seam are, in metres: more than the steps that places are
/// kept in, so that no two corners fall together.
pub const SEAM_M: f64 = 0.03;
/// Two sides no further apart than this are a seam, in metres.
const SEAM_MOST_M: f64 = 0.06;
/// The shortest side that may be one of a seam, in metres, and the fewest corners an outline
/// with a court has.
const SEAM_LEAST_M: f64 = 0.2;
const FEWEST_CORNERS: usize = 10;
/// A corner this near to the line between those beside it is none, in metres.
const STRAIGHT_M: f64 = 0.02;

/// One closed line of walls of a building: round all of it or round a court.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ring {
    /// Its corners, with the building on the left of the way they run, in metres.
    pub(crate) corners: Vec<Plan>,
    /// The numbers of the walls in the outline that each of its sides is made of. Empty where
    /// they are the same.
    walls: Vec<Vec<usize>>,
}

impl Ring {
    /// The line of walls round a building without courts.
    pub(crate) fn plain(corners: &[Plan]) -> Self {
        Self {
            corners: corners.to_vec(),
            walls: Vec::new(),
        }
    }

    /// The numbers of those sides that have one of some walls of the outline in them.
    pub(crate) fn sides_with(&self, walls: &[usize]) -> Vec<usize> {
        if self.walls.is_empty() {
            return walls.to_vec();
        }
        let sides = self.walls.iter().enumerate();
        sides
            .filter(|(_, own)| own.iter().any(|wall| walls.contains(wall)))
            .map(|(side, _)| side)
            .collect()
    }

    /// Without the corners between two walls that run on straight.
    /// The first corner of the building itself stays, for it is what that is known by.
    fn straightened(mut self, keeps_first: bool) -> Self {
        let mut index = usize::from(keeps_first);
        while index < self.corners.len() && self.corners.len() > 3 {
            let count = self.corners.len();
            let before = (index + count - 1) % count;
            let (a, at, b) = (
                self.corners[before],
                self.corners[index],
                self.corners[(index + 1) % count],
            );
            let way = (b.0 - a.0, b.1 - a.1);
            let long_m = hypot(way.0, way.1).max(1e-9);
            let off_m = ((at.0 - a.0) * way.1 - (at.1 - a.1) * way.0).abs() / long_m;
            if off_m > STRAIGHT_M {
                index += 1;
                continue;
            }
            let own = std::mem::take(&mut self.walls[index]);
            self.walls[before].extend(own);
            self.walls.remove(index);
            self.corners.remove(index);
        }
        self
    }
}

/// The seams of an outline whose courts nobody wrote down, as courts without a way in. A
/// building that has been moved goes by its outline alone.
pub(crate) fn seams_of(corners: &[Plan]) -> Vec<Court> {
    let count = corners.len();
    let near = |a: usize, b: usize| {
        let (a, b) = (corners[a % count], corners[b % count]);
        hypot(a.0 - b.0, a.1 - b.1) <= SEAM_MOST_M
    };
    let seams: Vec<usize> = (0..count).filter(|wall| is_seam(corners, *wall)).collect();
    let mut found = Vec::new();
    for (number, into) in seams.iter().copied().enumerate() {
        let mut later = seams.iter().copied().skip(number + 1);
        let Some(out) = later.find(|out| near(into, out + 1) && near(into + 1, *out)) else {
            continue;
        };
        if let (Ok(into), Ok(out)) = (u16::try_from(into), u16::try_from(out)) {
            found.push(Court {
                into,
                out,
                way_m: 0.0,
            });
        }
    }
    found
}

impl Building {
    /// The court that a wall leads into or out of along the cut, if it does. Nothing looks out
    /// of such a wall, and no door is in it.
    fn court_at(&self, wall: usize) -> Option<&Court> {
        let mut courts = self.courts.iter();
        courts.find(|court| usize::from(court.into) == wall || usize::from(court.out) == wall)
    }

    /// Whether a wall, counted from 0 as the corners are stored, is a side of the way into a
    /// court or of a seam. Nothing looks out of it and no door is in it.
    pub fn is_cut(&self, wall: usize) -> bool {
        self.court_at(wall).is_some()
    }

    /// Whether a wall, counted from 0 as the corners are stored, looks away from the building
    /// and not into one of its courts, nor onto the way into one.
    pub fn looks_out(&self, wall: usize) -> bool {
        let mut courts = self.courts.iter();
        !courts.any(|court| (court.into.into()..=court.out.into()).contains(&wall))
    }

    /// The numbers of the walls that are sides of cuts.
    pub(crate) fn cuts(&self) -> Vec<usize> {
        let walls = self.courts.iter();
        walls
            .flat_map(|court| [court.into.into(), court.out.into()])
            .collect()
    }

    /// How high a wall goes, in metres above the base: one beside the way into a court only to
    /// where the building goes on over that.
    pub fn wall_top_m(&self, wall: usize) -> f64 {
        let court = self.court_at(wall);
        f64::from(court.map_or(self.height_m, |court| court.way_m.min(self.height_m)))
    }

    /// What of it goes over the ways into its courts: the four corners of each, round from
    /// outside on the one side and back on the other, with how high it is over the base of the
    /// building, in metres.
    pub fn over_ways(&self) -> impl Iterator<Item = ([GeoPoint; 4], f32)> + '_ {
        let open = self.courts.iter().filter(|court| court.way_m > 0.0);
        open.filter_map(|court| {
            let (into, out) = (usize::from(court.into), usize::from(court.out));
            let at = |corner: usize| {
                let count = self.footprint.len().max(1);
                self.footprint.get(corner % count).copied()
            };
            Some((
                [at(into)?, at(into + 1)?, at(out)?, at(out + 1)?],
                court.way_m,
            ))
        })
    }

    /// Whether its courts name walls it has, each pair inside or outside every other.
    pub(crate) fn has_sound_courts(&self) -> bool {
        let count = self.footprint.len();
        let mut open: Vec<u16> = Vec::new();
        for wall in 0..count {
            for court in &self.courts {
                if usize::from(court.into) == wall {
                    open.push(court.out);
                }
            }
            if let Some(at) = open.iter().position(|out| usize::from(*out) == wall) {
                if at + 1 != open.len() {
                    return false;
                }
                open.pop();
            }
        }
        let is_sound = |court: &Court| {
            court.way_m.is_finite()
                && court.way_m >= 0.0
                && usize::from(court.into) + 2 < usize::from(court.out)
                && usize::from(court.out) < count
        };
        open.is_empty() && self.courts.iter().all(is_sound)
    }
}

/// Whether a wall of an outline is a side of a seam, which is no wall at all: another runs back
/// beside it.
pub(crate) fn is_seam(corners: &[Plan], wall: usize) -> bool {
    let count = corners.len();
    if count < FEWEST_CORNERS {
        return false;
    }
    let near =
        |a: &Plan, b: &Plan| (a.0 - b.0).abs() < SEAM_MOST_M && (a.1 - b.1).abs() < SEAM_MOST_M;
    let (Some(from), Some(to)) = (corners.get(wall), corners.get((wall + 1) % count)) else {
        return false;
    };
    hypot(to.0 - from.0, to.1 - from.1) > SEAM_LEAST_M
        && (0..count).any(|other| {
            other != wall && near(&corners[other], to) && near(&corners[(other + 1) % count], from)
        })
}

/// The lines of walls of a building with these corners: one round it, and one round each court.
pub(crate) fn rings_of(building: &Building, corners: &[Plan]) -> Vec<Ring> {
    if building.courts.is_empty() {
        return vec![Ring::plain(corners)];
    }
    let empty = || Ring {
        corners: Vec::new(),
        walls: Vec::new(),
    };
    let mut rings = vec![empty()];
    let mut within = vec![0];
    for (wall, corner) in corners.iter().enumerate() {
        let Some(ring) = within.last().and_then(|ring| rings.get_mut(*ring)) else {
            break;
        };
        ring.corners.push(*corner);
        let court = building.court_at(wall);
        ring.walls
            .push(court.map_or_else(|| vec![wall], |_| Vec::new()));
        match court {
            Some(court) if usize::from(court.into) == wall => {
                within.push(rings.len());
                rings.push(empty());
            }
            Some(_) => {
                within.pop();
            }
            None => {}
        }
    }
    let rings = rings.into_iter().enumerate();
    rings
        .map(|(number, ring)| ring.straightened(number == 0))
        .collect()
}

/// The outline of what covers a building: over the ways into its courts as well. The cut is
/// then a seam with no width at all.
pub(crate) fn covered<'a>(building: &Building, corners: &'a [Plan]) -> Cow<'a, [Plan]> {
    if building.courts.is_empty() {
        return Cow::Borrowed(corners);
    }
    let mut outline = Vec::with_capacity(corners.len() + building.courts.len() * 2);
    for (wall, corner) in corners.iter().enumerate() {
        outline.push(*corner);
        let out = building
            .courts
            .iter()
            .find(|it| usize::from(it.out) == wall);
        if let Some(court) = out {
            let into = usize::from(court.into);
            outline.extend(corners.get(into + 1));
            outline.extend(corners.get(into));
        }
    }
    Cow::Owned(outline)
}

/// Adds what of a building is over the ways into its courts: its two faces there and its
/// underside. Across a seam the faces go down to the ground.
pub(crate) fn add_over_ways(
    mesh: &mut BuiltMesh,
    site: &Site,
    building: &Building,
    corners: &[Plan],
    wall: [f32; 4],
) {
    let high_m = f64::from(building.height_m);
    for court in &building.courts {
        let low_m = f64::from(court.way_m).min(high_m);
        let (into, out) = (usize::from(court.into), usize::from(court.out));
        let at = |corner: usize| corners.get(corner % corners.len().max(1)).copied();
        let (Some(a), Some(b), Some(c), Some(d)) = (at(into), at(into + 1), at(out), at(out + 1))
        else {
            continue;
        };
        let place = |at: Plan, up_m: f64| site.world(at.0, at.1, up_m);
        for (from, to) in [(a, d), (c, b)] {
            mesh.quad(
                [
                    place(from, low_m),
                    place(to, low_m),
                    place(to, high_m),
                    place(from, high_m),
                ],
                wall,
            );
        }
        if low_m > 0.0 {
            mesh.quad(
                [
                    place(a, low_m),
                    place(b, low_m),
                    place(c, low_m),
                    place(d, low_m),
                ],
                wall,
            );
        }
    }
}

/// A court that a building is to stand round, in metres east and north.
pub struct Planned<'a> {
    /// The corners of the court, running either way.
    pub corners: &'a [Plan],
    /// How wide the way in is and how high above the building's base it is open, in metres.
    pub way_m: Plan,
    /// How good a place for the way in is, given where it comes out of the building and where
    /// into the court: the least is the best, and `None` for none at all there. Where nowhere
    /// will do the court has no way in.
    pub place: &'a dyn Fn(Plan, Plan) -> Option<f64>,
}

/// How far from a corner a cut is at least, in metres, and how far apart along the walls of a
/// court the places are that are looked at for one.
const FROM_CORNER_M: f64 = 0.12;
const PLACES_APART_M: f64 = 0.75;
const MOST_PLACES: usize = 24;
/// The most that a cut may meet a wall aslant, as the sine of the angle between them.
const LEAST_SQUARE: f64 = 0.6;
/// How far what the pieces of a floor cover may be from what its outline does, in square metres.
const AREA_OFF_M2: f64 = 0.05;

/// One place a cut can be at.
struct Cut {
    /// The wall of the outline it begins at, and that of the court it leads to.
    wall: usize,
    side: usize,
    /// Its four corners: in, and out again.
    a: Plan,
    b: Plan,
    c: Plan,
    d: Plan,
}

/// Where a line from a place along a way first meets a wall of one of some outlines: how far
/// ahead in metres, which outline, and which of its walls.
fn first_wall(outlines: &[&[Plan]], from: Plan, way: Plan) -> Option<(f64, usize, usize)> {
    let mut first: Option<(f64, usize, usize)> = None;
    for (number, outline) in outlines.iter().enumerate() {
        for (wall, (a, b)) in outline
            .iter()
            .zip(outline.iter().cycle().skip(1))
            .enumerate()
        {
            let side = (b.0 - a.0, b.1 - a.1);
            let cross = way.0 * side.1 - way.1 * side.0;
            let to = (a.0 - from.0, a.1 - from.1);
            let ahead_m = (to.0 * side.1 - to.1 * side.0) / cross;
            let share = (to.0 * way.1 - to.1 * way.0) / cross;
            if cross.abs() > 1e-9
                && ahead_m > 1e-4
                && (0.0..=1.0).contains(&share)
                && first.is_none_or(|(least_m, ..)| ahead_m < least_m)
            {
                first = Some((ahead_m, number, wall));
            }
        }
    }
    first
}

/// The places where a cut so wide can lead from a court, whose corners run clockwise, straight
/// out to a wall of the outline, with no other court between them.
fn cuts_to(
    (outline, courts): (&[Plan], &[Court]),
    court: &[Plan],
    others: &[&[Plan]],
    wide_m: f64,
) -> Vec<Cut> {
    let mut walls = vec![outline, court];
    walls.extend(others);
    let half_m = wide_m / 2.0;
    let mut found = Vec::new();
    for (side, (from, to)) in court.iter().zip(court.iter().cycle().skip(1)).enumerate() {
        let long_m = hypot(to.0 - from.0, to.1 - from.1);
        let free_m = long_m - wide_m - 2.0 * FROM_CORNER_M;
        if free_m.is_nan() || free_m < 0.0 {
            continue;
        }
        let along = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
        // The building is to the left.
        let inward = (-along.1, along.0);
        let steps = ((free_m / PLACES_APART_M).ceil() as usize).clamp(2, MOST_PLACES);
        for step in 0..=steps {
            let middle_m = FROM_CORNER_M + half_m + free_m * step as f64 / steps as f64;
            let at = |off_m: f64| {
                let along_m = middle_m + off_m;
                (from.0 + along.0 * along_m, from.1 + along.1 * along_m)
            };
            // As it leads in, the outline meets the far end of the wall of the court first.
            let (b, c) = (at(half_m), at(-half_m));
            let ahead = [b, at(0.0), c].map(|from| first_wall(&walls, from, inward));
            let [Some(to_a), Some(between), Some(to_d)] = ahead else {
                continue;
            };
            let wall = to_a.2;
            let is_one_wall = [to_a, between, to_d]
                .iter()
                .all(|it| it.1 == 0 && it.2 == wall);
            let is_cut =
                |court: &Court| wall == usize::from(court.into) || wall == usize::from(court.out);
            if !is_one_wall || courts.iter().any(is_cut) {
                continue;
            }
            let place =
                |from: Plan, far_m: f64| (from.0 + inward.0 * far_m, from.1 + inward.1 * far_m);
            let (a, d) = (place(b, to_a.0), place(c, to_d.0));
            let (start, end) = (outline[wall], outline[(wall + 1) % outline.len()]);
            let way = (end.0 - start.0, end.1 - start.1);
            let way_m = hypot(way.0, way.1).max(1e-9);
            let aside = (way.0 * inward.1 - way.1 * inward.0).abs() / way_m;
            let from_start = |at: Plan| hypot(at.0 - start.0, at.1 - start.1);
            if aside < LEAST_SQUARE
                || from_start(a) < FROM_CORNER_M
                || from_start(d) > way_m - FROM_CORNER_M
                || from_start(a) >= from_start(d)
            {
                continue;
            }
            found.push(Cut {
                wall,
                side,
                a,
                b,
                c,
                d,
            });
        }
    }
    found
}

/// Gives the outline of a building, which runs counter-clockwise in metres, courts that it
/// stands round. The first corner stays the first. `None` if one of them is not within the
/// outline, or touches it or another.
pub fn stand_round(outline: &[Plan], planned: &[Planned<'_>]) -> Option<(Vec<Plan>, Vec<Court>)> {
    let mut joined = outline.to_vec();
    let mut courts: Vec<Court> = Vec::new();
    let mut left: Vec<(Vec<Plan>, &Planned<'_>)> = planned
        .iter()
        .map(|court| {
            let mut corners = court.corners.to_vec();
            if signed_area_m2(&corners) > 0.0 {
                corners.reverse();
            }
            (corners, court)
        })
        .collect();
    let floor_m2 = signed_area_m2(outline)
        + left
            .iter()
            .map(|(corners, _)| signed_area_m2(corners))
            .sum::<f64>();
    let middle = |a: Plan, b: Plan| (f64::midpoint(a.0, b.0), f64::midpoint(a.1, b.1));
    let holds_any = |outline: &[Plan], of: &[Plan]| of.iter().any(|at| holds_point(outline, *at));
    for (number, (corners, _)) in left.iter().enumerate() {
        let is_within = corners.iter().all(|at| holds_point(outline, *at));
        let mut others = left
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != number);
        if !is_within
            || holds_any(corners, outline)
            || others.any(|(_, (other, _))| holds_any(corners, other))
        {
            return None;
        }
    }
    while !left.is_empty() {
        // Ways in first, wherever there can be one, then the seams. Either may lead to a court
        // that is joined to the outline already.
        let best = |is_way: bool| {
            let mut best: Option<(f64, usize, Cut)> = None;
            for (number, (corners, court)) in left.iter().enumerate() {
                let others: Vec<&[Plan]> = left
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != number)
                    .map(|(_, (corners, _))| corners.as_slice())
                    .collect();
                let wide_m = if is_way { court.way_m.0 } else { SEAM_M };
                for cut in cuts_to((&joined, &courts), corners, &others, wide_m) {
                    let (from, to) = (middle(cut.a, cut.d), middle(cut.b, cut.c));
                    let cost = if is_way {
                        (court.place)(from, to)
                    } else {
                        Some(hypot(to.0 - from.0, to.1 - from.1))
                    };
                    let Some(cost) = cost else { continue };
                    if best.as_ref().is_none_or(|(least, ..)| cost < *least) {
                        best = Some((cost, number, cut));
                    }
                }
            }
            best
        };
        let (is_way, (_, number, cut)) = match best(true) {
            Some(best) => (true, best),
            None => (false, best(false)?),
        };
        let (corners, court) = left.remove(number);
        let count = corners.len();
        let more = u16::try_from(count + 4).ok()?;
        for court in &mut courts {
            for wall in [&mut court.into, &mut court.out] {
                if usize::from(*wall) > cut.wall {
                    *wall = wall.checked_add(more)?;
                }
            }
        }
        courts.push(Court {
            into: u16::try_from(cut.wall + 1).ok()?,
            out: u16::try_from(cut.wall + 3 + count).ok()?,
            way_m: if is_way { court.way_m.1 as f32 } else { 0.0 },
        });
        let round = corners
            .iter()
            .cycle()
            .skip(cut.side + 1)
            .take(count)
            .copied();
        let more: Vec<Plan> = [cut.a, cut.b]
            .into_iter()
            .chain(round)
            .chain([cut.c, cut.d])
            .collect();
        joined.splice(cut.wall + 1..cut.wall + 1, more);
    }
    let pieces_m2: f64 = triangulate(&joined)
        .iter()
        .map(|three| signed_area_m2(&three.map(|corner| joined[corner])))
        .sum();
    let is_whole = (pieces_m2 - signed_area_m2(&joined)).abs() < AREA_OFF_M2
        && signed_area_m2(&joined) <= floor_m2 + AREA_OFF_M2;
    is_whole.then_some((joined, courts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{buildings_solid, door_of};
    use crate::tile::{BuiltTile, GeoPoint, Roof};
    use ow_geo::{Geodetic, TileId};

    const OUTER: [Plan; 4] = [(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)];
    const YARD: [Plan; 4] = [(10.0, 10.0), (18.0, 10.0), (18.0, 20.0), (10.0, 20.0)];
    const SECOND: [Plan; 4] = [(22.0, 10.0), (30.0, 10.0), (30.0, 20.0), (22.0, 20.0)];

    fn south(from: Plan, _: Plan) -> Option<f64> {
        (from.1 < 0.1).then_some((from.0 - 12.0).abs())
    }

    fn nowhere(_: Plan, _: Plan) -> Option<f64> {
        None
    }

    fn planned<'a>(
        corners: &'a [Plan],
        place: &'a dyn Fn(Plan, Plan) -> Option<f64>,
    ) -> Planned<'a> {
        Planned {
            corners,
            way_m: (2.4, 2.6),
            place,
        }
    }

    /// A block of flats 9 m high round its courts.
    fn block(planned: &[Planned<'_>], roof: Roof) -> BuiltTile {
        let (outline, courts) = stand_round(&OUTER, planned).unwrap();
        let first = GeoPoint::new(-118.49, 34.02);
        let id = TileId::containing(
            15,
            first.latitude_deg.to_radians(),
            first.longitude_deg.to_radians(),
        );
        let site = Site::at(first, 20.0);
        let mut tile = BuiltTile::empty(id);
        tile.buildings.push(Building {
            footprint: outline
                .iter()
                .map(|at| {
                    let at = Geodetic::from_ecef(site.world(at.0, at.1, 0.0));
                    GeoPoint::new(at.longitude_deg(), at.latitude_deg())
                })
                .collect(),
            base_m: 20.0,
            height_m: 9.0,
            roof,
            roof_height_m: 2.0,
            wall_color: [200; 3],
            roof_color: [150, 90, 70],
            purpose: crate::Purpose::Flats,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts,
            stilts: None,
        });
        tile
    }

    /// How many faces of a mesh a line down from high over a place meets, and how high over the
    /// base they are, in metres, from above.
    fn under(tile: &BuiltTile, at: Plan) -> Vec<f64> {
        let mesh = buildings_solid(tile, &|_| 0);
        let building = &tile.buildings[0];
        let site = Site::at(building.footprint[0], f64::from(building.base_m));
        let mut found = Vec::new();
        for three in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = three.map(|index| {
                let [x, y, z] = mesh.positions[index as usize].map(f64::from);
                let world = mesh.center + ow_math::DVec3::new(x, y, z);
                let place = Geodetic::from_ecef(world);
                let point = GeoPoint::new(place.longitude_deg(), place.latitude_deg());
                site.local(point, place.height_m)
            });
            let flat = [(a.0, a.1), (b.0, b.1), (c.0, c.1)];
            let area = signed_area_m2(&flat);
            if area.abs() < 1e-4 || !holds_point(&flat, at) {
                continue;
            }
            let share = |one: Plan, two: Plan| signed_area_m2(&[one, two, at]) / area;
            let up = c.2 * share(flat[0], flat[1])
                + a.2 * share(flat[1], flat[2])
                + b.2 * share(flat[2], flat[0]);
            found.push(up);
        }
        found.sort_by(|a, b| b.total_cmp(a));
        found
    }

    #[test]
    fn a_court_is_open_to_the_sky_and_its_way_in_goes_under_the_building() {
        for roof in [Roof::Flat, Roof::Gabled, Roof::Hipped] {
            let tile = block(&[planned(&YARD, &south)], roof);
            let building = &tile.buildings[0];
            assert_eq!(building.courts.len(), 1);
            assert!(building.has_sound_courts());
            assert!(under(&tile, (14.0, 15.0)).is_empty(), "{roof:?}");
            // Beside it there is a roof, and over the way in a roof and an underside.
            assert!(under(&tile, (5.0, 15.0))[0] > 8.9, "{roof:?}");
            let over = under(&tile, (12.0, 5.0));
            assert!(
                over[0] > 8.9 && (over[over.len() - 1] - 2.6).abs() < 0.02,
                "{over:?}"
            );
        }
    }

    #[test]
    fn a_court_with_no_way_in_leaves_no_gap() {
        let tile = block(&[planned(&YARD, &nowhere)], Roof::Flat);
        let building = &tile.buildings[0];
        let [court] = building.courts[..] else {
            panic!("one court");
        };
        assert_eq!(court.way_m, 0.0);
        let site = Site::at(building.footprint[0], 20.0);
        let corners = crate::mesh::local_corners(building, &site);
        assert!(is_seam(&corners, court.into.into()) && is_seam(&corners, court.out.into()));
        assert_eq!(
            (0..corners.len())
                .filter(|it| is_seam(&corners, *it))
                .count(),
            2
        );
        let rings = rings_of(building, &corners);
        assert_eq!(rings.len(), 2);
        assert_eq!(rings[0].corners.len(), 4);
        assert_eq!(rings[1].corners.len(), 4);
        assert!(signed_area_m2(&rings[1].corners) < 0.0);
        // No section of its walls that can be lost is in the seam.
        for section in 0..crate::mesh::WALL_SECTIONS {
            let hole = crate::mesh::breach_of(building, section).unwrap();
            let (east, north, _) = site.local(hole.point, 20.0);
            let off = |ring: &Ring| crate::ruin::from_outline_m(&ring.corners, (east, north));
            assert!(rings.iter().any(|ring| off(ring) < 0.05), "{east} {north}");
        }
    }

    #[test]
    fn courts_lead_to_one_another_and_keep_the_numbers_of_their_walls() {
        // The second is only reached through the first.
        let through = |from: Plan, to: Plan| {
            (from.0 > 17.9 && from.0 < 18.1 && to.0 > 21.9).then_some((to.1 - 15.0).abs())
        };
        let plans = [planned(&SECOND, &through), planned(&YARD, &south)];
        let tile = block(&plans, Roof::Flat);
        let building = &tile.buildings[0];
        assert_eq!(building.courts.len(), 2);
        assert!(building.has_sound_courts());
        for at in [(14.0, 15.0), (26.0, 15.0)] {
            assert!(under(&tile, at).is_empty());
        }
        assert_eq!(under(&tile, (20.0, 15.0)).len(), 2);
        let site = Site::at(building.footprint[0], 20.0);
        let corners = crate::mesh::local_corners(building, &site);
        let rings = rings_of(building, &corners);
        assert_eq!(
            rings
                .iter()
                .map(|ring| ring.corners.len())
                .collect::<Vec<_>>(),
            [4, 4, 4]
        );
        let read = BuiltTile::decode(&tile.encode()).unwrap();
        assert_eq!(read.buildings[0].courts, building.courts);
        assert_eq!(read.buildings[0].footprint.len(), building.footprint.len());
        assert!(
            door_of(
                &read,
                &read.places.first().copied().unwrap_or(crate::Place {
                    building: 0,
                    edge: 0,
                    along: 0.5,
                    floor_m: 20.0,
                    kind: 0,
                    seed: 1,
                    letting: crate::Letting::default(),
                })
            )
            .is_some()
        );
    }

    #[test]
    fn a_building_known_by_its_outline_alone_still_has_its_seams() {
        let square = |from: f64, to: f64| [(from, from), (to, from), (to, to), (from, to)];
        let (outline, hole) = (square(0.0, 30.0), square(10.0, 20.0));
        let (corners, courts) = stand_round(&outline, &[planned(&hole, &nowhere)]).unwrap();
        assert_eq!(courts.len(), 1);
        assert_eq!(seams_of(&corners), courts);
        assert!(seams_of(&outline).is_empty());
    }

    #[test]
    fn a_building_round_a_court_falls_and_loses_its_wings_without_harm() {
        for roof in [Roof::Flat, Roof::Gabled] {
            let tile = block(&[planned(&YARD, &south)], roof);
            let fallen = crate::mesh::building_mesh(&tile, 0, 1 << crate::ruin::FALLEN);
            assert!(fallen.triangle_count() > 0);
            // Whatever run of its walls is lost, the rest still stands.
            for lost in 0..40 {
                let mesh = crate::mesh::building_mesh(&tile, 0, 0b1_1111 << lost);
                assert!(mesh.triangle_count() > 50, "{roof:?} {lost}");
            }
        }
    }

    #[test]
    fn what_is_no_court_is_refused() {
        let beyond = [(35.0, 10.0), (45.0, 10.0), (45.0, 20.0), (35.0, 20.0)];
        assert_eq!(stand_round(&OUTER, &[planned(&beyond, &nowhere)]), None);
        let mut tile = block(&[planned(&YARD, &south)], Roof::Flat);
        tile.buildings[0].courts[0].out = 90;
        assert!(!tile.buildings[0].has_sound_courts());
        // What does not fit is not written.
        let read = BuiltTile::decode(&tile.encode()).unwrap();
        assert!(read.buildings[0].courts.is_empty());
    }
}
