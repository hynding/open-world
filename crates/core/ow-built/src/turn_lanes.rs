//! Lanes for turning left where streets come to lights, and the arrows painted in the lanes
//! there.
//!
//! The map gives a road a width and no lanes, so where there is a lane to turn left from follows
//! from the width. A street with one lane each way has room for a third between them for the last
//! stretch before the lights: whoever turns left waits there, the others go by on their right,
//! and those who come out of the junction keep to their edge until they are past it. Of three
//! lanes that go the same way the first is for turning left alone. Where a main road has two each
//! way there is no room, and the lane by the middle is for both.
//!
//! What is painted and where traffic drives are worked out here, so that the two agree.

use crate::bike_lane::bike_lane_m;
use crate::tile::{Road, RoadKind};

/// How wide the lane in the middle of a street is, in metres.
const POCKET_M: f64 = 3.0;
/// The narrowest a street is that has one, in metres.
const STREET_FROM_M: f64 = 9.0;
/// How far from the middle of the street the middle of a car is that goes by beside it, where a
/// bicycle may be at its other side, in metres.
const BY_IT_M: f64 = 2.85;
/// How far it goes back from the stop line at the most and at the least, and how long the way
/// over into it is, in metres.
const LONG_M: (f64, f64) = (34.0, 14.0);
const TAPER_M: f64 = 15.0;
/// The share of a street that it and the way into it take up at the most: there may be another at
/// the other end.
const SHARE_MOST: f64 = 0.45;
/// How many lanes that go one way there are where the first is for turning left alone.
const LANES_FROM: usize = 3;
/// How far before the stop line the point of the first arrow is, how far on from it the next
/// one's is, and how many there are at the most, the lengths in metres.
const ARROW_BEFORE_M: f64 = 3.0;
const ARROWS_APART_M: f64 = 15.0;
const ARROWS_MOST: usize = 2;
/// How long an arrow is, in metres. They are seen from low down.
const ARROW_M: f64 = 3.4;
/// Half the width of its shaft and of its head, and how long that is, in metres.
const SHAFT_HALF_M: f64 = 0.075;
const HEAD_HALF_M: f64 = 0.33;
const HEAD_M: f64 = 1.15;
/// How far up an arrow it turns to the side, and how far out the foot of the head is then, in
/// metres.
const TURNS_AT_M: f64 = 2.0;
const TURNED_OUT_M: f64 = 0.28;

/// Which ways cars may go on from the end of a road.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ways {
    /// To the left.
    pub left: bool,
    /// Straight on.
    pub on: bool,
    /// To the right.
    pub right: bool,
}

/// From where cars turn left at the end of a road.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum LeftLane {
    /// From the lane by the middle, which others take too, or not at all.
    #[default]
    Shared,
    /// From a lane of its own in the middle of a street with one lane each way.
    Middle(Pocket),
    /// From the first of the lanes that go that way, which is for them alone.
    First,
}

impl LeftLane {
    /// From where cars turn left at the end of a road so many metres long, where they can go
    /// `ways` and stop `back_m` metres before it.
    pub fn of(road: &Road, length_m: f64, ways: Ways, back_m: f64) -> Self {
        if !(ways.left && ways.on) || road.round.is_some() {
            return Self::Shared;
        }
        if road.goes_one_way() {
            return if road.kind == RoadKind::Major && road.lanes_each_way() >= LANES_FROM {
                Self::First
            } else {
                Self::Shared
            };
        }
        Pocket::of(road, length_m, back_m).map_or(Self::Shared, Self::Middle)
    }

    /// Whether those who turn left have a lane to themselves.
    pub fn is_own(&self) -> bool {
        !matches!(self, Self::Shared)
    }
}

/// A lane for turning left in the middle of a street, at one of its ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pocket {
    /// How far from the end of the street its cars stop, and how far before that it begins, in
    /// metres.
    pub back_m: f64,
    /// See [`Pocket::back_m`].
    pub long_m: f64,
    /// Half the width of the street, in metres.
    half_m: f64,
    has_bicycles: bool,
}

impl Pocket {
    fn of(road: &Road, length_m: f64, back_m: f64) -> Option<Self> {
        let width_m = f64::from(road.width_m);
        let long_m = (length_m * SHARE_MOST - back_m - TAPER_M).min(LONG_M.0);
        (road.kind == RoadKind::Minor && width_m >= STREET_FROM_M && long_m >= LONG_M.1).then_some(
            Self {
                back_m,
                long_m,
                half_m: width_m * 0.5,
                has_bicycles: bike_lane_m(road).is_some(),
            },
        )
    }

    /// Half the width of the lane, which is in the middle of the street, in metres.
    pub fn half_wide_m(&self) -> f64 {
        POCKET_M * 0.5
    }

    /// How far from the end of the street it begins to open, in metres.
    pub fn reaches_m(&self) -> f64 {
        self.back_m + self.long_m + TAPER_M
    }

    /// How much of it there is so many metres from the end of the street: 1 beside it, and less
    /// where it opens, down to 0.
    pub fn open(&self, from_end_m: f64) -> f64 {
        ((self.reaches_m() - from_end_m) / TAPER_M).clamp(0.0, 1.0)
    }

    /// How far from the middle of the street those go who go by it, either way, in metres.
    pub fn others_m(&self) -> f64 {
        if self.has_bicycles {
            BY_IT_M
        } else {
            (self.half_m + self.half_wide_m()) * 0.5
        }
    }
}

/// A face of an arrow: its corners in turn, as metres to the right and ahead of its foot.
pub(crate) type Face = [(f64, f64); 4];

/// A band from one place to another, so many metres to each side.
fn band(from: (f64, f64), to: (f64, f64), half_m: f64) -> Face {
    let (right, ahead) = (to.0 - from.0, to.1 - from.1);
    let long_m = ow_math::hypot(right, ahead).max(1e-6);
    let (aside, along) = (ahead / long_m * half_m, right / long_m * half_m);
    [
        (from.0 - aside, from.1 + along),
        (from.0 + aside, from.1 - along),
        (to.0 + aside, to.1 - along),
        (to.0 - aside, to.1 + along),
    ]
}

/// The arrow that is painted in a lane from which cars go so, or nothing where there is no way.
pub(crate) fn arrow(ways: Ways) -> Vec<Face> {
    let mut faces = Vec::new();
    let top_m = if ways.on {
        ARROW_M - HEAD_M
    } else {
        TURNS_AT_M
    };
    if ways == Ways::default() {
        return faces;
    }
    faces.push(band((0.0, 0.0), (0.0, top_m), SHAFT_HALF_M));
    if ways.on {
        faces.push([
            (-HEAD_HALF_M, top_m),
            (HEAD_HALF_M, top_m),
            (0.0, ARROW_M),
            (0.0, ARROW_M),
        ]);
    }
    for side in [(ways.left, -1.0), (ways.right, 1.0)]
        .into_iter()
        .filter_map(|(is_so, side)| is_so.then_some(side))
    {
        // Lower down where another goes on past it.
        let from_m = if ways.on {
            TURNS_AT_M - 1.0
        } else {
            TURNS_AT_M
        };
        let foot = (side * TURNED_OUT_M, from_m + 0.35);
        faces.push(band((0.0, from_m), foot, SHAFT_HALF_M * 2.0));
        let (low, high) = (
            (foot.0, foot.1 - HEAD_M * 0.55),
            (foot.0, foot.1 + HEAD_M * 0.55),
        );
        let tip = (side * (TURNED_OUT_M + HEAD_HALF_M * 1.7), foot.1 + 0.25);
        faces.push(if side > 0.0 {
            [low, tip, high, high]
        } else {
            [high, tip, low, low]
        });
    }
    faces
}

/// What is painted in the lanes of a road at one of its ends: for each, how far to the right of
/// its middle line the middle of the lane is for whoever comes, in metres, and the ways.
pub(crate) fn lanes_at(road: &Road, left: LeftLane, ways: Ways) -> Vec<(f64, Ways)> {
    let half_m = f64::from(road.width_m) * 0.5;
    if let LeftLane::Middle(pocket) = left {
        let only_left = Ways {
            left: true,
            ..Ways::default()
        };
        return vec![
            (0.0, only_left),
            (
                pocket.others_m(),
                Ways {
                    left: false,
                    ..ways
                },
            ),
        ];
    }
    let of = road.lanes_each_way();
    if of < 2 {
        return Vec::new();
    }
    (0..of)
        .map(|index| {
            let middle = (index as f64 + 0.5) / of as f64;
            let right_m = if road.goes_one_way() {
                half_m * (2.0 * middle - 1.0)
            } else {
                half_m * middle
            };
            let own = Ways {
                left: ways.left && index == 0,
                on: ways.on && !(index == 0 && left == LeftLane::First),
                right: ways.right && index + 1 == of,
            };
            (right_m, own)
        })
        .collect()
}

/// How far before the stop line the foot of each arrow in a lane is, in metres, where the road
/// has `room_m` metres for them.
pub(crate) fn arrows_at(room_m: f64) -> impl Iterator<Item = f64> {
    (0..ARROWS_MOST)
        .map(|number| ARROW_BEFORE_M + ARROW_M + number as f64 * ARROWS_APART_M)
        .filter(move |foot_m| *foot_m <= room_m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::{GeoPoint, RoadPoint};

    const ALL: Ways = Ways {
        left: true,
        on: true,
        right: true,
    };

    fn road(kind: RoadKind, width_m: f32, one_way: bool) -> Road {
        let point = RoadPoint {
            point: GeoPoint::new(0.0, 0.0),
            height_m: 0.0,
        };
        Road {
            points: vec![point; 2],
            width_m,
            kind,
            one_way,
            bridges: Vec::new(),
            leans: Vec::new(),
            trains: crate::Trains::default(),
            crowns: Vec::new(),
            round: None,
            columns: None,
            steps: false,
        }
    }

    #[test]
    fn a_street_has_a_lane_to_turn_left_from_where_there_is_room() {
        for width_m in [9.0, 10.5] {
            let street = road(RoadKind::Minor, width_m, false);
            let LeftLane::Middle(pocket) = LeftLane::of(&street, 120.0, ALL, 8.0) else {
                panic!("{width_m}");
            };
            // A bus goes by another that waits, and has the road under it.
            let by_m = pocket.others_m();
            assert!(by_m >= 2.0 * 1.3 && by_m + 1.3 <= f64::from(width_m) * 0.5);
            assert_eq!(pocket.open(8.0), 1.0);
            assert_eq!(pocket.open(8.0 + pocket.long_m), 1.0);
            assert_eq!(pocket.open(pocket.reaches_m()), 0.0);
            // What is at the other end has room as well.
            assert!(pocket.reaches_m() * 2.0 < 120.0);
            assert_eq!(LeftLane::of(&street, 50.0, ALL, 8.0), LeftLane::Shared);
            let only_left = Ways { on: false, ..ALL };
            assert_eq!(
                LeftLane::of(&street, 120.0, only_left, 8.0),
                LeftLane::Shared
            );
        }
    }

    #[test]
    fn of_three_lanes_one_is_for_turning_left() {
        let way = road(RoadKind::Major, 9.9, true);
        let left = LeftLane::of(&way, 60.0, ALL, 8.0);
        assert_eq!(left, LeftLane::First);
        let lanes = lanes_at(&way, left, ALL);
        let ways: Vec<[bool; 3]> = lanes
            .iter()
            .map(|(_, ways)| [ways.left, ways.on, ways.right])
            .collect();
        assert_eq!(
            ways,
            [
                [true, false, false],
                [false, true, false],
                [false, true, true]
            ]
        );
        assert!(lanes[0].0 < 0.0 && lanes[2].0 > 0.0);
        let main = road(RoadKind::Major, 12.0, false);
        let left = LeftLane::of(&main, 200.0, ALL, 8.0);
        assert_eq!(left, LeftLane::Shared);
        assert!(lanes_at(&main, left, ALL)[0].1.left);
        assert!(!lanes_at(&main, left, ALL)[1].1.left);
    }

    #[test]
    fn an_arrow_points_where_cars_go_and_is_seen_from_above() {
        for bits in 0..8_u8 {
            let ways = Ways {
                left: bits & 1 > 0,
                on: bits & 2 > 0,
                right: bits & 4 > 0,
            };
            let faces = arrow(ways);
            assert_eq!(faces.is_empty(), bits == 0);
            for face in &faces {
                let area: f64 = (0..4)
                    .map(|at| (face[at], face[(at + 1) % 4]))
                    .map(|(a, b)| a.0 * b.1 - a.1 * b.0)
                    .sum();
                assert!(area > 0.0, "{face:?}");
            }
            let corners = || faces.iter().flatten();
            assert_eq!(corners().any(|at| at.0 < -0.4), ways.left);
            assert_eq!(corners().any(|at| at.0 > 0.4), ways.right);
            assert_eq!(corners().any(|at| at.1 > 3.2), ways.on);
        }
    }
}
