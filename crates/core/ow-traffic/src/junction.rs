//! Who goes first where roads meet.
//!
//! The map says where roads meet and how big they are, not which
//! junctions have lights or signs. So that is worked out: where three or
//! more big roads meet there are lights, where a street meets a bigger
//! road the street gives way, and where equals meet everyone stops and
//! goes in the order they came.

use crate::RoadClass;
use ow_math::wrap_angle;
use std::f64::consts::{FRAC_PI_4, PI, TAU};

/// The fewest roads that must meet to make a junction: fewer is one road
/// going on.
const ARMS_LEAST: usize = 3;

/// One road where it meets others.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arm {
    /// The compass direction it leaves the junction in, in radians.
    pub heading_rad: f64,
    /// The kind of road it is.
    pub class: RoadClass,
}

/// How the drivers on one arm know when to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Control {
    /// Lights. Arms with the same number have green together: 0 for the
    /// main road and 1 for the one across it.
    Lights(u8),
    /// This road goes first and does not stop.
    Free,
    /// Stop, then go when nobody on the main road is near.
    GiveWay,
    /// Everyone stops and goes in the order they came.
    AllStop,
    /// A roundabout: whoever is on it goes first, and with nobody near on it a driver
    /// goes on without stopping.
    Round,
}

/// Of two streets that are as big, the one that runs nearer to this way is the main one, as a
/// compass direction in radians. It is well off both the ways of a town that is laid out by the
/// compass and of one that is turned half way from it, so that of all the junctions along a
/// street the same one is.
const LEADS_RAD: f64 = 0.35;

/// How far off that way a street runs, one way or the other, in radians.
fn off_lead_rad(heading_rad: f64) -> f64 {
    let off_rad = (heading_rad - LEADS_RAD).rem_euclid(PI);
    off_rad.min(PI - off_rad)
}

/// How each arm of a junction is run, in the order the arms are given.
/// `None` where fewer than three meet.
pub fn controls(arms: &[Arm]) -> Option<Vec<Control>> {
    if arms.len() < ARMS_LEAST {
        return None;
    }
    let size = |arm: &Arm| match arm.class {
        RoadClass::Major => 2,
        RoadClass::Minor => 1,
        // Only a ramp ends at a junction, and it is what gives way.
        RoadClass::Motorway | RoadClass::Street => 0,
    };
    let big = arms.iter().filter(|arm| size(arm) > 0).count();
    let largest = arms.iter().map(size).max().unwrap_or(0);
    let main = arms
        .iter()
        .filter(|arm| size(arm) == largest)
        .min_by(|a, b| off_lead_rad(a.heading_rad).total_cmp(&off_lead_rad(b.heading_rad)))?;
    if big >= ARMS_LEAST {
        // The lights follow the lie of the roads: whatever runs along
        // the main road has green together.
        return Some(
            arms.iter()
                .map(|arm| {
                    let off = (arm.heading_rad - main.heading_rad).rem_euclid(PI);
                    Control::Lights(u8::from((FRAC_PI_4..PI - FRAC_PI_4).contains(&off)))
                })
                .collect(),
        );
    }
    if arms.iter().all(|arm| size(arm) == largest) {
        return Some(vec![Control::AllStop; arms.len()]);
    }
    Some(
        arms.iter()
            .map(|arm| {
                if size(arm) == largest {
                    Control::Free
                } else {
                    Control::GiveWay
                }
            })
            .collect(),
    )
}

/// How a car goes through a junction: the compass directions it comes in and goes out in, in
/// radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Movement {
    /// The direction it drives in as it comes.
    pub from_rad: f64,
    /// The direction it drives in as it leaves.
    pub to_rad: f64,
}

impl Movement {
    /// How far to the side of the middle of a road its cars come and go, as an angle seen from
    /// the middle of the junction, in radians. Cars keep to the right.
    const ASIDE_RAD: f64 = 0.12;
    /// Two roads out of a junction that are nearer to each other than this are one, in radians.
    const SAME_ROAD_RAD: f64 = 0.2;

    /// Where on the edge of the junction the car comes in and goes out, as compass directions
    /// from its middle, in radians from 0 to a full turn.
    fn on_edge(&self) -> (f64, f64) {
        (
            (self.from_rad + PI - Self::ASIDE_RAD).rem_euclid(TAU),
            (self.to_rad + Self::ASIDE_RAD).rem_euclid(TAU),
        )
    }

    /// Whether two cars that go like this get into each other's way: their ways cross, or lead
    /// into the same road from different ones.
    pub fn conflicts(&self, other: &Self) -> bool {
        let apart = |one: f64, two: f64| wrap_angle(one - two).abs();
        if apart(self.from_rad, other.from_rad) < Self::SAME_ROAD_RAD {
            // One is behind the other.
            return false;
        }
        if apart(self.to_rad, other.to_rad) < Self::SAME_ROAD_RAD {
            return true;
        }
        // Two lines across a circle meet if only one end of the one lies between those of the
        // other.
        let (in_rad, out_rad) = self.on_edge();
        let long_rad = (out_rad - in_rad).rem_euclid(TAU);
        let is_between = |at_rad: f64| (at_rad - in_rad).rem_euclid(TAU) < long_rad;
        let (other_in, other_out) = other.on_edge();
        is_between(other_in) != is_between(other_out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn arm(heading_rad: f64, class: RoadClass) -> Arm {
        Arm { heading_rad, class }
    }

    #[test]
    fn two_roads_end_to_end_are_no_junction() {
        let road = [arm(0.0, RoadClass::Major), arm(PI, RoadClass::Major)];
        assert_eq!(controls(&road), None);
    }

    #[test]
    fn big_roads_that_cross_have_lights_that_follow_the_roads() {
        use RoadClass::{Major, Minor, Street};
        let cross = [
            arm(0.1, Major),
            arm(FRAC_PI_2, Minor),
            arm(PI, Major),
            arm(-FRAC_PI_2 + 0.2, Street),
        ];
        let (along, across) = (Control::Lights(0), Control::Lights(1));
        assert_eq!(controls(&cross), Some(vec![along, across, along, across]));
    }

    #[test]
    fn a_street_gives_way_to_a_road_and_equals_all_stop() {
        use RoadClass::{Minor, Street};
        let side = [arm(0.0, Minor), arm(PI, Minor), arm(FRAC_PI_2, Street)];
        let run = [Control::Free, Control::Free, Control::GiveWay];
        assert_eq!(controls(&side), Some(run.to_vec()));
        let equals = [arm(0.0, Street), arm(PI, Street), arm(FRAC_PI_2, Street)];
        assert_eq!(controls(&equals), Some(vec![Control::AllStop; 3]));
    }

    #[test]
    fn only_cars_whose_ways_cross_or_join_are_in_each_others_way() {
        let (north, east, south, west) = (0.0, FRAC_PI_2, PI, -FRAC_PI_2);
        let goes = |from_rad: f64, to_rad: f64| Movement { from_rad, to_rad };
        let meet = |one: Movement, other: Movement| {
            assert_eq!(one.conflicts(&other), other.conflicts(&one));
            one.conflicts(&other)
        };
        let on = goes(north, north);
        // Who comes the other way passes, unless they turn left across it.
        assert!(!meet(on, goes(south, south)));
        assert!(!meet(on, goes(south, west)), "they turn right");
        assert!(meet(on, goes(south, east)), "they turn left");
        // Two who turn left pass before each other.
        assert!(!meet(goes(north, west), goes(south, east)));
        // From the sides.
        assert!(meet(on, goes(east, east)) && meet(on, goes(west, west)));
        assert!(
            meet(on, goes(east, north)),
            "from the left into the same road"
        );
        assert!(
            meet(on, goes(west, north)),
            "from the right into the same road"
        );
        assert!(meet(on, goes(west, south)), "it turns left across");
        assert!(!meet(on, goes(east, south)), "it turns right, clear of it");
        // A turn to the right keeps out of all but what goes its way.
        let right = goes(north, east);
        assert!(!meet(right, goes(west, west)) && !meet(right, goes(south, south)));
        assert!(meet(right, goes(east, east)) && meet(right, goes(south, east)));
        // Nobody is in the way of who comes behind them.
        assert!(!meet(on, goes(north, west)));
    }
}
