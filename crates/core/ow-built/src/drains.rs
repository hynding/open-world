//! The storm drains and the sewers under the streets that somebody can walk through: a chamber
//! under each iron cover, with rungs up to it, and a straight drain from one chamber to the next.

use crate::manholes::{Manhole, Pipe};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};
use std::collections::BTreeSet;

/// How wide a drain is and how high in its middle, in metres.
pub const DRAIN_WIDE_M: f64 = 1.8;
/// See [`DRAIN_WIDE_M`].
pub const DRAIN_HIGH_M: f64 = 2.15;
/// How far the wall of a chamber is from its middle, and how high its ceiling, in metres.
pub const CHAMBER_M: f64 = 1.5;
/// See [`CHAMBER_M`].
pub const CHAMBER_HIGH_M: f64 = 2.7;
/// How near a wall the middle of somebody who walks there comes, in metres.
pub const WALKS_OFF_WALL_M: f64 = 0.42;
/// How much ground there is over the ceiling of a drain, in metres, and how far apart that is
/// looked at along it.
const OVER_M: f64 = 0.9;
const LOOKS_EVERY_M: f64 = 7.0;
/// The steepest drain, as its fall against its length.
const STEEPEST: f64 = 0.2;

/// A chamber under a cover.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shaft {
    /// Which cover it is under, by its place among those of its tile.
    pub cover: usize,
    /// The middle of the cover, on the road.
    pub top: Geodetic,
    /// How high its floor is, in metres above the ellipsoid.
    pub floor_m: f64,
}

impl Shaft {
    /// The middle of its floor.
    pub fn floor(&self) -> Geodetic {
        Geodetic {
            height_m: self.floor_m,
            ..self.top
        }
    }
}

/// A drain from one chamber to another, by their places among the shafts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leg {
    /// Where it begins.
    pub from: usize,
    /// Where it ends.
    pub to: usize,
}

/// A place in the drains, and how far along which drain it is, in metres, if not in a chamber.
pub type InDrains = (Geodetic, Option<(usize, f64)>);

/// The chambers and drains that can be walked to from one cover.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Drains {
    /// Whether these are storm drains or sewers.
    pub pipe: Pipe,
    /// The chambers. The first is the one they were laid out from.
    pub shafts: Vec<Shaft>,
    /// The drains between them.
    pub legs: Vec<Leg>,
}

impl Drains {
    /// Those no farther than `within_m` metres from the cover with number `start` among
    /// `covers`, by way of `links` ([`crate::drains_between`]). `ground_m` gives the height of
    /// the ground at a place. Where the ground dips too deep, and where `is_barred` says that
    /// something else is there, a drain is walled up.
    pub fn from_cover(
        covers: &[Manhole],
        links: &[(usize, usize)],
        (start, within_m): (usize, f64),
        ground_m: &dyn Fn(Geodetic) -> Option<f64>,
        is_barred: &dyn Fn(Geodetic) -> bool,
    ) -> Option<Self> {
        let top = |cover: usize| {
            let point = covers.get(cover)?.point;
            let flat = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let height_m = ground_m(flat).filter(|_| !is_barred(flat))?;
            Some(Geodetic { height_m, ..flat })
        };
        let first = top(start)?;
        let frame = LocalFrame::at(first);
        let pipe = covers.get(start)?.pipe;
        let mut drains = Self {
            pipe,
            shafts: vec![Shaft {
                cover: start,
                top: first,
                floor_m: first.height_m - pipe.deep_m().0,
            }],
            legs: Vec::new(),
        };
        let mut dug = BTreeSet::from([start]);
        let mut next = 0;
        while let Some(shaft) = drains.shafts.get(next).copied() {
            for (a, b) in links {
                let other = match shaft.cover {
                    cover if cover == *a => *b,
                    cover if cover == *b => *a,
                    _ => continue,
                };
                let known = drains.shafts.iter().position(|it| it.cover == other);
                if known.is_some_and(|known| known <= next) {
                    // It was dug from the other end, or there is none.
                    continue;
                }
                let place = match known.and_then(|known| drains.shafts.get(known)) {
                    Some(shaft) => Some(shaft.floor()),
                    None if dug.contains(&other) => None,
                    None => top(other).filter(|top| {
                        let off = frame.to_local(top.to_ecef());
                        hypot(off.x, off.z) <= within_m
                    }),
                };
                let Some(place) = place else { continue };
                let fixed = known.is_some();
                let Some(floor_m) = reaches(&shaft, (place, fixed), pipe, ground_m, is_barred)
                else {
                    continue;
                };
                let to = known.unwrap_or_else(|| {
                    drains.shafts.push(Shaft {
                        cover: other,
                        top: place,
                        floor_m,
                    });
                    drains.shafts.len() - 1
                });
                dug.insert(other);
                drains.legs.push(Leg { from: next, to });
            }
            next += 1;
        }
        Some(drains)
    }

    /// The ends of a drain: the middles of the floors of its two chambers.
    pub fn ends(&self, leg: Leg) -> Option<(Geodetic, Geodetic)> {
        let floor = |index: usize| self.shafts.get(index).map(Shaft::floor);
        Some((floor(leg.from)?, floor(leg.to)?))
    }

    /// The place on the floor nearest to one, as far from the walls as somebody who walks there
    /// keeps, and how far along which drain that is, in metres, if it is not in a chamber.
    /// `None` without any drains.
    pub fn kept_in(&self, at: Geodetic) -> Option<InDrains> {
        let frame = LocalFrame::at(at);
        let mut nearest: Option<(f64, InDrains)> = None;
        let mut offer = |x: f64, z: f64, height_m: f64, on: Option<(usize, f64)>| {
            let off_m = hypot(x, z);
            if nearest.is_none_or(|(least_m, ..)| off_m < least_m - 1e-9) {
                let level = Geodetic::from_ecef(frame.to_world(DVec3::new(x, 0.0, z)));
                nearest = Some((off_m, (Geodetic { height_m, ..level }, on)));
            }
        };
        for shaft in &self.shafts {
            let to = frame.to_local(shaft.floor().to_ecef());
            let off_m = hypot(to.x, to.z);
            let room_m = CHAMBER_M - WALKS_OFF_WALL_M;
            let share = if off_m <= room_m {
                0.0
            } else {
                1.0 - room_m / off_m
            };
            offer(to.x * share, to.z * share, shaft.floor_m, None);
        }
        for (index, leg) in self.legs.iter().enumerate() {
            let Some((from, to)) = self.ends(*leg) else {
                continue;
            };
            let [a, b] = [from, to].map(|end| frame.to_local(end.to_ecef()));
            let way = DVec3::new(b.x - a.x, 0.0, b.z - a.z);
            let long_m = way.length();
            if long_m < 1e-3 {
                continue;
            }
            let way = way * (1.0 / long_m);
            let along_m = (-a.x * way.x - a.z * way.z).clamp(0.0, long_m);
            let (x, z) = (a.x + way.x * along_m, a.z + way.z * along_m);
            let off_m = hypot(x, z);
            let room_m = DRAIN_WIDE_M * 0.5 - WALKS_OFF_WALL_M;
            let share = if off_m <= room_m {
                0.0
            } else {
                1.0 - room_m / off_m
            };
            let height_m = from.height_m + (to.height_m - from.height_m) * (along_m / long_m);
            offer(x * share, z * share, height_m, Some((index, along_m)));
        }
        nearest.map(|(_, place)| place)
    }

    /// The chamber under whose cover a place is, where the rungs are.
    pub fn shaft_at(&self, at: Geodetic, within_m: f64) -> Option<usize> {
        let frame = LocalFrame::at(at);
        self.shafts.iter().position(|shaft| {
            let to = frame.to_local(shaft.floor().to_ecef());
            hypot(to.x, to.z) < within_m && to.y.abs() < CHAMBER_HIGH_M
        })
    }
}

/// How high the floor of a chamber is that a drain from `shaft` comes to, in metres above the
/// ellipsoid, if it can be dug: under the cover at `to`, or at `to` where that is the floor
/// itself and `is_fixed`.
fn reaches(
    shaft: &Shaft,
    (to, is_fixed): (Geodetic, bool),
    pipe: Pipe,
    ground_m: &dyn Fn(Geodetic) -> Option<f64>,
    is_barred: &dyn Fn(Geodetic) -> bool,
) -> Option<f64> {
    let frame = LocalFrame::at(shaft.top);
    let end = frame.to_local(to.to_ecef());
    let long_m = hypot(end.x, end.z);
    if long_m < CHAMBER_M * 2.5 {
        return None;
    }
    let mut floor_m = if is_fixed {
        to.height_m
    } else {
        to.height_m - pipe.deep_m().0
    };
    let steps = (long_m / LOOKS_EVERY_M).ceil().max(2.0) as u32;
    for step in 1..steps {
        let share = f64::from(step) / f64::from(steps);
        let level = DVec3::new(end.x * share, 0.0, end.z * share);
        let over = Geodetic::from_ecef(frame.to_world(level));
        if is_barred(over) {
            return None;
        }
        let roof_m = ground_m(over)? - DRAIN_HIGH_M - OVER_M;
        let here_m = shaft.floor_m + (floor_m - shaft.floor_m) * share;
        if here_m > roof_m {
            if is_fixed {
                return None;
            }
            floor_m = shaft.floor_m + (roof_m - shaft.floor_m) / share;
        }
    }
    let is_level_enough = (floor_m - shaft.floor_m).abs() < STEEPEST * long_m;
    (is_level_enough && (is_fixed || to.height_m - floor_m < pipe.deep_m().1)).then_some(floor_m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::GeoPoint;

    /// Covers 60 metres apart along a parallel, each joined to the next.
    fn row(many: usize) -> (Vec<Manhole>, Vec<(usize, usize)>) {
        let covers = (0..many).map(|index| Manhole {
            point: GeoPoint::new(-118.49 + index as f64 * 60.0 / 92_300.0, 34.02),
            height_m: 30.0,
            road: 0,
            along_m: index as f64 * 60.0,
            pipe: Pipe::Drain,
            heading_rad: 0.0,
        });
        let links = (1..many).map(|index| (index - 1, index)).collect();
        (covers.collect(), links)
    }

    fn laid(many: usize, ground_m: impl Fn(Geodetic) -> Option<f64>) -> Drains {
        let (covers, links) = row(many);
        Drains::from_cover(&covers, &links, (1, 150.0), &ground_m, &|_| false).unwrap()
    }

    #[test]
    fn drains_go_as_far_as_they_are_asked_for_and_lie_under_the_ground() {
        let drains = laid(9, |_| Some(30.0));
        assert_eq!((drains.shafts.len(), drains.legs.len()), (4, 3));
        assert_eq!(drains.shafts[0].cover, 1);
        assert!(
            drains
                .shafts
                .iter()
                .all(|it| it.floor_m == 30.0 - Pipe::Drain.deep_m().0)
        );
        // A dip of two metres between the first two: the drain goes deeper there.
        let dips = |at: Geodetic| {
            let east_m = (at.longitude_rad.to_degrees() + 118.49) * 92_300.0;
            let dip_m = 2.0 * (1.0 - ((east_m - 30.0) / 12.0).abs()).max(0.0);
            Some(30.0 - dip_m)
        };
        let drains = laid(2, dips);
        assert_eq!(drains.legs.len(), 1);
        assert!(drains.shafts[1].floor_m < 30.0 - Pipe::Drain.deep_m().0 - 0.5);
        // A gorge is not gone under.
        let drains = laid(2, |at| dips(at).map(|up_m| 30.0 - (30.0 - up_m) * 6.0));
        assert_eq!((drains.shafts.len(), drains.legs.len()), (1, 0));
    }

    #[test]
    fn whoever_walks_there_is_kept_off_the_walls_and_finds_the_rungs() {
        let drains = laid(3, |_| Some(30.0));
        let frame = LocalFrame::at(drains.shafts[0].floor());
        let at = |x: f64, z: f64| Geodetic::from_ecef(frame.to_world(DVec3::new(x, 0.0, z)));
        let kept = |x: f64, z: f64| {
            let (place, on) = drains.kept_in(at(x, z)).unwrap();
            (frame.to_local(place.to_ecef()), on)
        };
        let (place, on) = kept(20.0, 4.0);
        assert!((place.x - 20.0).abs() < 0.01 && on.is_some());
        assert!((place.z - (DRAIN_WIDE_M * 0.5 - WALKS_OFF_WALL_M)).abs() < 0.01);
        let (place, on) = kept(0.0, 9.0);
        assert!((place.z - (CHAMBER_M - WALKS_OFF_WALL_M)).abs() < 0.01 && on.is_none());
        // Within, nobody is moved.
        let (place, _) = kept(-12.0, 0.2);
        assert!((place.x + 12.0).abs() < 0.01 && (place.z - 0.2).abs() < 0.01);
        assert!((place.y).abs() < 0.01);
        assert_eq!(drains.shaft_at(at(0.3, 0.3), 0.8), Some(0));
        assert_eq!(drains.shaft_at(at(5.0, 0.0), 0.8), None);
    }
}
