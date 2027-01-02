//! The pieces a part of a bridge falls in: where each begins, where it comes to rest and how
//! it gets there.

use ow_built::{BridgePart, GeoPoint};
use ow_destruction::{BridgeRules, FallsAs, fallen_m};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, hypot};

/// How much lower than the road the top of a piece is before it falls, in metres, so that the
/// road covers it for whoever has not been told yet.
const UNDER_ROAD_M: f64 = 0.03;
/// How far an end that stays caught slips, in metres.
const SLIPS_M: f64 = 0.25;
/// How far a part may be from straight to fall in one piece, in metres.
const STRAIGHT_M: f64 = 0.4;
/// How much of its thickness a piece may sink into the ground where that is uneven.
const SINKS_SHARE: f64 = 0.4;

/// A part as it lies in a plan about its middle: the place of each point in metres east and
/// north, and how high it is.
pub(super) struct Line {
    pub(super) frame: LocalFrame,
    points: Vec<(DVec3, f64)>,
    long_m: f64,
}

/// A place of the map at sea level.
fn at_sea(at: GeoPoint) -> Geodetic {
    Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0)
}

impl Line {
    pub(super) fn of(part: &BridgePart) -> Self {
        let count = part.line.len().max(1) as f64;
        let (east, north) = part.line.iter().fold((0.0, 0.0), |sum, (at, _)| {
            (
                sum.0 + at.longitude_deg / count,
                sum.1 + at.latitude_deg / count,
            )
        });
        let frame = LocalFrame::at(at_sea(GeoPoint::new(east, north)));
        let points: Vec<(DVec3, f64)> = (part.line.iter())
            .map(|(at, height_m)| {
                let local = frame.to_local(at_sea(*at).to_ecef());
                (DVec3::new(local.x, 0.0, local.z), f64::from(*height_m))
            })
            .collect();
        let long_m = points
            .windows(2)
            .map(|pair| pair[0].0.distance(pair[1].0))
            .sum();
        Self {
            frame,
            points,
            long_m,
        }
    }

    /// The place so many metres along it, and how high the road is there.
    pub(super) fn at(&self, along_m: f64) -> (DVec3, f64) {
        let mut left_m = along_m.max(0.0);
        for pair in self.points.windows(2) {
            let [(from, low_m), (to, high_m)] = pair else {
                continue;
            };
            let long_m = from.distance(*to);
            if left_m <= long_m {
                let share = left_m / long_m.max(1e-9);
                return (
                    *from + (*to - *from) * share,
                    low_m + (high_m - low_m) * share,
                );
            }
            left_m -= long_m;
        }
        self.points.last().copied().unwrap_or_default()
    }

    fn is_straight(&self) -> bool {
        let (from, to) = (self.at(0.0).0, self.at(self.long_m).0);
        let way = (to - from).normalize_or(DVec3::ZERO);
        self.points.iter().all(|(at, _)| {
            let off = *at - from;
            (off - way * off.dot(way)).length() < STRAIGHT_M
        })
    }

    /// The same place as the map has it.
    pub(super) fn on_map(&self, at: DVec3, height_m: f64) -> Geodetic {
        let at = Geodetic::from_ecef(self.frame.to_world(at));
        Geodetic { height_m, ..at }
    }

    /// Its middle, with how high the road is there.
    pub(super) fn middle(&self) -> Geodetic {
        let (at, height_m) = self.at(self.long_m * 0.5);
        self.on_map(at, height_m)
    }

    /// Where a place in Earth-centred metres is by it: how far along, how far to its right,
    /// both in metres, and how high the road is beside it. `None` when it is before one of its
    /// ends.
    pub(super) fn beside(&self, at: DVec3) -> Option<(f64, f64, f64)> {
        let local = self.frame.to_local(at);
        let flat = DVec3::new(local.x, 0.0, local.z);
        let mut gone_m = 0.0;
        let mut nearest: Option<(f64, f64, f64)> = None;
        for pair in self.points.windows(2) {
            let [(from, low_m), (to, high_m)] = pair else {
                continue;
            };
            let long_m = from.distance(*to);
            let way = (*to - *from) * (1.0 / long_m.max(1e-9));
            let off = flat - *from;
            let along_m = off.dot(way);
            let right_m = off.dot(DVec3::new(-way.z, 0.0, way.x));
            let is_by = (-0.5..=long_m + 0.5).contains(&along_m);
            if is_by && nearest.is_none_or(|(_, known_m, _)| right_m.abs() < known_m.abs()) {
                let share = (along_m / long_m.max(1e-9)).clamp(0.0, 1.0);
                nearest = Some((gone_m + along_m, right_m, low_m + (high_m - low_m) * share));
            }
            gone_m += long_m;
        }
        nearest
    }

    /// Places all along it, so many metres apart at most, with how high the road is.
    pub(super) fn places(&self, apart_m: f64) -> impl Iterator<Item = (DVec3, f64)> + '_ {
        let count = (self.long_m / apart_m).ceil().max(1.0) as u32;
        (0..=count).map(move |number| self.at(self.long_m * f64::from(number) / f64::from(count)))
    }

    /// The direction it runs in at a place along it, as a unit vector on the plan.
    pub(super) fn way_at(&self, along_m: f64) -> DVec3 {
        let (from, to) = (self.at(along_m - 0.5).0, self.at(along_m + 0.5).0);
        (to - from).normalize_or(DVec3::new(0.0, 0.0, -1.0))
    }

    pub(super) fn long_m(&self) -> f64 {
        self.long_m
    }
}

/// One piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Piece {
    /// Its ends on the plan about the middle of the part, in metres.
    ends: (DVec3, DVec3),
    /// How high the top of each end is before it falls, and when it lies, in metres above the
    /// ellipsoid.
    from_m: (f64, f64),
    rests_m: (f64, f64),
    /// Which of its ends stay caught.
    held: (bool, bool),
    /// How long it is, in metres.
    pub(super) long_m: f64,
}

/// How far under the top of the deck what is under a place of a part is: the height there, in
/// metres above the ellipsoid, if it is known.
pub(super) type Under<'a> = dyn Fn(Geodetic) -> Option<f64> + 'a;

/// The pieces a part falls in, or `None` while the ground under it is not known. There are none
/// when it holds.
pub(super) fn pieces_of(
    part: &BridgePart,
    line: &Line,
    rules: &BridgeRules,
    lot: f64,
    under: &Under<'_>,
) -> Option<Vec<Piece>> {
    let side_m = f64::from(part.half_wide_m) * 0.8;
    // The highest there is under the deck across it.
    let ground_m = |along_m: f64| {
        let (at, height_m) = line.at(along_m);
        let way = line.way_at(along_m);
        let right = DVec3::new(-way.z, 0.0, way.x);
        [-side_m, 0.0, side_m]
            .into_iter()
            .map(|out_m| under(line.on_map(at + right * out_m, height_m)))
            .try_fold(f64::MIN, |highest_m, found| Some(highest_m.max(found?)))
    };
    let long_m = line.long_m();
    let up_m = |along_m: f64| Some(line.at(along_m).1 - ground_m(along_m)?);
    let up = (up_m(0.0)?, up_m(long_m * 0.5)?, up_m(long_m)?);
    let thick_m = part.thick_m();
    let up = (up.0 - thick_m, up.1 - thick_m, up.2 - thick_m);
    let Some(falls) = rules.falls_as(long_m, up, line.is_straight(), lot) else {
        return Some(Vec::new());
    };
    let spans: Vec<(f64, f64, (bool, bool))> = match falls {
        FallsAs::Ramp { first_holds } => vec![(0.0, long_m, (first_holds, !first_holds))],
        FallsAs::Two => vec![
            (0.0, long_m * 0.5, (true, false)),
            (long_m * 0.5, long_m, (false, true)),
        ],
        FallsAs::Flat(count) => (0..count)
            .map(|number| {
                let at = |number: u32| long_m * f64::from(number) / f64::from(count);
                (at(number), at(number + 1), (false, false))
            })
            .collect(),
    };
    let piece = |(begins_m, ends_m, held): (f64, f64, (bool, bool))| {
        let ((from, from_m), (to, to_m)) = (line.at(begins_m), line.at(ends_m));
        let (from_m, to_m) = (from_m - UNDER_ROAD_M, to_m - UNDER_ROAD_M);
        let lies_m = |along_m: f64, top_m: f64, is_held: bool| {
            let rests_m = ground_m(along_m)? + thick_m;
            Some(if is_held {
                top_m - SLIPS_M
            } else {
                rests_m.min(top_m)
            })
        };
        let mut rests_m = (
            lies_m(begins_m, from_m, held.0)?,
            lies_m(ends_m, to_m, held.1)?,
        );
        // No hump between its ends comes through it.
        let mut short_m: f64 = 0.0;
        for share in [0.25, 0.5, 0.75] {
            let ground_m = ground_m(begins_m + (ends_m - begins_m) * share)?;
            let lies_m = rests_m.0 + (rests_m.1 - rests_m.0) * share;
            let least_m = ground_m + thick_m * (1.0 - SINKS_SHARE);
            // What is caught at one end comes up at the other alone.
            let counts = match held {
                (true, _) => share,
                (_, true) => 1.0 - share,
                _ => 1.0,
            };
            short_m = short_m.max((least_m - lies_m) / counts);
        }
        if !held.0 {
            rests_m.0 = (rests_m.0 + short_m).min(from_m);
        }
        if !held.1 {
            rests_m.1 = (rests_m.1 + short_m).min(to_m);
        }
        Some(Piece {
            ends: (from, to),
            from_m: (from_m, to_m),
            rests_m,
            held,
            long_m: hypot(from.distance(to), to_m - from_m),
        })
    };
    spans.into_iter().map(piece).collect()
}

impl Piece {
    /// Where the middle of its top is once it has been falling for so many seconds; whoever
    /// faces -Z there faces its other end.
    pub(super) fn at(&self, frame: &LocalFrame, after_s: f64, gravity_m_s2: f64) -> Transform {
        let is_held = self.held.0 || self.held.1;
        let now_m = |from_m: f64, rests_m: f64| {
            from_m - fallen_m(from_m - rests_m, after_s, gravity_m_s2, is_held)
        };
        let ups_m = (
            now_m(self.from_m.0, self.rests_m.0),
            now_m(self.from_m.1, self.rests_m.1),
        );
        let long_m = self.long_m.max(0.1);
        let pitch_rad = ((ups_m.1 - ups_m.0) / long_m).clamp(-1.0, 1.0).asin();
        let (from, to) = self.ends;
        let way = (to - from).normalize_or(DVec3::new(0.0, 0.0, -1.0));
        let half_m = long_m * 0.5 * pitch_rad.cos();
        let middle = match self.held {
            (true, _) => from + way * half_m,
            (_, true) => to - way * half_m,
            _ => (from + to) * 0.5,
        };
        let middle = DVec3::new(middle.x, (ups_m.0 + ups_m.1) * 0.5, middle.z);
        let heading_rad = way.x.atan2(-way.z);
        let rotation = frame.orientation()
            * DQuat::from_rotation_y(-heading_rad)
            * DQuat::from_rotation_x(pitch_rad);
        Transform::from_translation(frame.to_world(middle)).with_rotation(rotation.as_quat())
    }

    /// How far it falls at most, in metres.
    pub(super) fn falls_m(&self) -> f64 {
        (self.from_m.0 - self.rests_m.0).max(self.from_m.1 - self.rests_m.1)
    }

    /// For how long it falls, in seconds.
    pub(super) fn takes_s(&self, gravity_m_s2: f64) -> f64 {
        (2.0 * self.falls_m().max(0.0) / gravity_m_s2.max(0.1)).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::RoadKind;
    use ow_math::Vec3;

    /// A part 24 m long that runs east, 16 m high.
    fn part() -> BridgePart {
        let north = 34.0_f64;
        let east = 12.0 / (111_320.0 * north.to_radians().cos());
        BridgePart {
            line: vec![
                (GeoPoint::new(-118.5 - east, north), 16.0),
                (GeoPoint::new(-118.5 + east, north), 16.0),
            ],
            half_wide_m: 6.0,
            road_m: 9.0,
            kind: RoadKind::Minor,
        }
    }

    fn lies(ground: &Under<'_>, lot: f64) -> (Line, Vec<Piece>) {
        let (part, rules) = (part(), BridgeRules::default());
        let line = Line::of(&part);
        let pieces = pieces_of(&part, &line, &rules, lot, ground).unwrap();
        (line, pieces)
    }

    /// The heights of both ends of the top of a piece, in metres, the first first.
    fn ends_m(line: &Line, piece: &Piece, after_s: f64) -> [f64; 2] {
        let at = piece.at(&line.frame, after_s, 9.81);
        let half_m = piece.long_m as f32 * 0.5;
        [half_m, -half_m].map(|z| {
            let end = at.translation + (at.rotation * Vec3::new(0.0, 0.0, z)).as_dvec3();
            Geodetic::from_ecef(end).height_m
        })
    }

    #[test]
    fn over_level_ground_it_becomes_a_ramp() {
        for (lot, caught) in [(0.2, 0), (0.8, 1)] {
            let (line, pieces) = lies(&|_| Some(10.0), lot);
            let [piece] = pieces[..] else {
                panic!("{pieces:?}")
            };
            let begins = ends_m(&line, &piece, 0.0);
            assert!(
                begins.iter().all(|m| (m - 15.97).abs() < 0.02),
                "{begins:?}"
            );
            let rests = ends_m(&line, &piece, 5.0);
            assert!((rests[caught] - 15.72).abs() < 0.02, "{rests:?}");
            assert!((rests[1 - caught] - 10.9).abs() < 0.02, "{rests:?}");
            // And the caught end is where it was.
            let half_way = ends_m(&line, &piece, 0.5);
            assert!(half_way[1 - caught] < 15.0 && half_way[1 - caught] > 11.0);
        }
    }

    #[test]
    fn over_a_cutting_it_breaks_in_two_that_meet() {
        let middle = at_sea(GeoPoint::new(-118.5, 34.0)).to_ecef();
        let cut = |at: Geodetic| {
            let away_m = Geodetic {
                height_m: 0.0,
                ..at
            }
            .to_ecef()
            .distance(middle);
            Some(10.0 + (away_m - 4.0).clamp(0.0, 8.0) * 0.6)
        };
        let (line, pieces) = lies(&cut, 0.2);
        let [one, other] = pieces[..] else {
            panic!("{pieces:?}")
        };
        let (one, other) = (ends_m(&line, &one, 9.0), ends_m(&line, &other, 9.0));
        assert!((one[1] - other[0]).abs() < 0.05, "{one:?} {other:?}");
        assert!(one[0] > 15.5 && one[1] < 12.5 && other[1] > 15.5);
    }

    #[test]
    fn one_near_the_ground_holds_and_an_unknown_ground_is_waited_for() {
        assert!(lies(&|_| Some(14.5), 0.2).1.is_empty());
        let (part, rules) = (part(), BridgeRules::default());
        let line = Line::of(&part);
        assert!(pieces_of(&part, &line, &rules, 0.2, &|_| None).is_none());
        // From high up it lies flat.
        let (line, pieces) = lies(&|_| Some(-20.0), 0.2);
        assert_eq!(pieces.len(), 2);
        for piece in &pieces {
            let rests = ends_m(&line, piece, 9.0);
            assert!(rests.iter().all(|m| (m + 19.1).abs() < 0.05), "{rests:?}");
        }
    }

    #[test]
    fn a_place_is_found_beside_it() {
        let line = Line::of(&part());
        let at = line.frame.to_world(DVec3::new(3.0, 0.0, 2.0));
        let (along_m, right_m, height_m) = line.beside(at).unwrap();
        assert!((along_m - 15.0).abs() < 0.05 && (right_m - 2.0).abs() < 0.01);
        assert_eq!(height_m, 16.0);
        let beyond = line.frame.to_world(DVec3::new(14.0, 0.0, 0.0));
        assert!(line.beside(beyond).is_none());
    }
}
