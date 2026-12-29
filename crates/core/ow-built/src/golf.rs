//! The parts of a golf course as somebody who plays needs them, and which tee leads to which
//! hole.
//!
//! The map has tees, fairways, greens and bunkers, but not which belong together. A green lies
//! at the end of its fairway and the tee is near the other end; a green with no long fairway is
//! reached from its tee in one stroke.

use crate::car_park::{each_area, point_at};
use crate::grounds::reach_of;
use crate::tile::{BuiltTile, GeoPoint, PavedKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::hypot;
use ow_math::polygon::{holds_point, signed_area_m2};

type Plan = (f64, f64);

/// The smallest green a hole is played to, in square metres: smaller ones are to practise on.
const GREEN_FROM_M2: f64 = 150.0;
/// How near a green its fairway comes, in metres.
const FAIRWAY_NEAR_M: f64 = 15.0;
/// A fairway that begins this far from the green is one to play along, in metres.
const ALONG_FROM_M: f64 = 140.0;
/// How far from the beginning of its fairway a tee is at most, in metres.
const TEE_WITHIN_M: f64 = 250.0;
/// How much of the way from there to the green there is at least from the tee.
const TEE_BEHIND: f64 = 0.8;
/// How long a hole is that is played in one stroke, the least and the most, in metres.
const ONE_STROKE_M: (f64, f64) = (60.0, 235.0);
/// What a metre of such a hole counts against one from a tee to a fairway.
const ONE_STROKE_COUNTS: f64 = 0.75;

/// A tee, a fairway, a green or a bunker.
#[derive(Debug, Clone, PartialEq)]
pub struct GolfGround {
    /// Which of them.
    pub kind: PavedKind,
    /// Its corners in order.
    pub outline: Vec<GeoPoint>,
    /// Its middle, where a green has its hole and its flag.
    pub middle: GeoPoint,
}

impl GolfGround {
    /// How far a place is from it, in metres: nothing on it.
    pub fn away_m(&self, at: GeoPoint) -> f64 {
        let frame = LocalFrame::at(geodetic(at));
        let outline: Vec<Plan> = self
            .outline
            .iter()
            .map(|corner| plan(&frame, *corner))
            .collect();
        away_m((0.0, 0.0), &outline)
    }
}

fn geodetic(at: GeoPoint) -> Geodetic {
    Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0)
}

/// A place in metres east and north in a frame.
fn plan(frame: &LocalFrame, at: GeoPoint) -> Plan {
    let at = frame.to_local(geodetic(at).to_ecef());
    (at.x, -at.z)
}

/// The parts of golf courses that a tile has. A green without room for its flag is left out.
pub fn golf_grounds(tile: &BuiltTile) -> Vec<GolfGround> {
    let mut found = Vec::new();
    each_area(tile, &mut |_, laid, frame| {
        let kind = laid.area.kind;
        if !matches!(
            kind,
            PavedKind::Tee | PavedKind::Fairway | PavedKind::Green | PavedKind::Bunker
        ) {
            return;
        }
        let (middle, _) = reach_of(laid);
        if kind == PavedKind::Green && !laid.outline.holds(middle) {
            return;
        }
        found.push(GolfGround {
            kind,
            outline: laid
                .area
                .outline
                .iter()
                .map(|corner| corner.point)
                .collect(),
            middle: point_at(frame, middle),
        });
    });
    found
}

/// How far a place is from the side between two corners, in metres.
fn from_side_m(at: Plan, a: Plan, b: Plan) -> f64 {
    let (way, from) = ((b.0 - a.0, b.1 - a.1), (at.0 - a.0, at.1 - a.1));
    let long2 = (way.0 * way.0 + way.1 * way.1).max(1e-9);
    let share = ((from.0 * way.0 + from.1 * way.1) / long2).clamp(0.0, 1.0);
    hypot(from.0 - way.0 * share, from.1 - way.1 * share)
}

/// How far a place is from a ground, in metres: nothing on it.
fn away_m(at: Plan, outline: &[Plan]) -> f64 {
    if holds_point(outline, at) {
        return 0.0;
    }
    let next = outline.iter().cycle().skip(1);
    outline
        .iter()
        .zip(next)
        .map(|(a, b)| from_side_m(at, *a, *b))
        .fold(f64::INFINITY, f64::min)
}

/// Where the hole is that is played from a tee, among the grounds round it, if there is one.
pub fn golf_pin<'a>(
    tee: &GolfGround,
    grounds: impl Iterator<Item = &'a GolfGround> + Clone,
) -> Option<GeoPoint> {
    let frame = LocalFrame::at(geodetic(tee.middle));
    let plan = |at: GeoPoint| plan(&frame, at);
    let outline = |ground: &GolfGround| -> Vec<Plan> {
        ground.outline.iter().map(|corner| plan(*corner)).collect()
    };
    let fairways: Vec<Vec<Plan>> = grounds
        .clone()
        .filter(|ground| ground.kind == PavedKind::Fairway)
        .map(outline)
        .collect();
    let mut best: Option<(f64, GeoPoint)> = None;
    for green in grounds.filter(|ground| ground.kind == PavedKind::Green) {
        if signed_area_m2(&outline(green)).abs() < GREEN_FROM_M2 {
            continue;
        }
        let pin = plan(green.middle);
        let long_m = hypot(pin.0, pin.1);
        let fairway = fairways
            .iter()
            .map(|fairway| (away_m(pin, fairway), fairway))
            .filter(|(away_m, _)| *away_m < FAIRWAY_NEAR_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        // The corner of the fairway that is furthest from the green is where it begins.
        let begins = fairway
            .and_then(|(_, fairway)| {
                let far = |at: &Plan| hypot(at.0 - pin.0, at.1 - pin.1);
                let corners = fairway.iter().map(|at| (far(at), *at));
                corners.max_by(|a, b| a.0.total_cmp(&b.0))
            })
            .filter(|(far_m, _)| *far_m >= ALONG_FROM_M);
        let costs = match begins {
            Some((far_m, at)) => {
                let to_it_m = hypot(at.0, at.1);
                if to_it_m > TEE_WITHIN_M || long_m < far_m * TEE_BEHIND {
                    continue;
                }
                to_it_m
            }
            None if (ONE_STROKE_M.0..ONE_STROKE_M.1).contains(&long_m) => {
                long_m * ONE_STROKE_COUNTS
            }
            None => continue,
        };
        if best.is_none_or(|(least, _)| costs < least) {
            best = Some((costs, green.middle));
        }
    }
    best.map(|(_, pin)| pin)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ground so long and wide about a place, in metres east and north.
    fn ground(kind: PavedKind, (east, north): Plan, (wide, long): Plan) -> GolfGround {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.08, -118.45, 0.0));
        let at = |x: f64, y: f64| point_at(&frame, (east + x, north + y));
        GolfGround {
            kind,
            outline: vec![
                at(-wide, -long),
                at(wide, -long),
                at(wide, long),
                at(-wide, long),
            ],
            middle: at(0.0, 0.0),
        }
    }

    #[test]
    fn a_tee_leads_along_its_fairway_or_over_to_a_green() {
        let tee = ground(PavedKind::Tee, (0.0, 0.0), (3.0, 6.0));
        let grounds = [
            tee.clone(),
            // The fairway of the hole, with its green at the far end.
            ground(PavedKind::Fairway, (0.0, 200.0), (15.0, 130.0)),
            ground(PavedKind::Green, (0.0, 325.0), (10.0, 12.0)),
            // The green of the hole before, right beside the tee, and one to practise on.
            ground(PavedKind::Green, (30.0, 0.0), (10.0, 12.0)),
            ground(PavedKind::Green, (0.0, 80.0), (4.0, 4.0)),
        ];
        let pin = golf_pin(&tee, grounds.iter());
        assert_eq!(pin, Some(grounds[2].middle));
        // A short hole over the way, from a tee of its own.
        let short = ground(PavedKind::Tee, (120.0, 500.0), (3.0, 3.0));
        let green = ground(PavedKind::Green, (240.0, 520.0), (10.0, 10.0));
        let all = grounds.iter().chain([&short, &green]);
        assert_eq!(golf_pin(&short, all), Some(green.middle));
        assert_eq!(golf_pin(&tee, [&tee].into_iter()), None);
        assert_eq!(tee.away_m(tee.middle), 0.0);
        assert!((short.away_m(green.middle) - 118.2).abs() < 0.5);
    }
}
