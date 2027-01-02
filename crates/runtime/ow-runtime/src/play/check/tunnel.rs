//! The headless check of a tunnel under level ground.
//!
//! Someone drives a car down into it, under its ceiling and up out of it again, and must
//! be on its roadway all the way and not on the ground above. Then they walk back over
//! it, and must be on the ground above and not on its roadway.

use super::traversal::walk_to;
use super::{Coast, Session, coast_height_m, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, OnFoot};
use ow_terrain::{Bore, BoreSection};

/// Where it runs, in metres east of the start, which is where the car beside the start
/// is parked, and how wide it is.
const EAST_M: f64 = 3.5;
const WIDE_M: f64 = 12.0;
/// Where it begins, where its roadway comes to be level, where it begins to rise, and
/// where it ends, in metres north of the start.
const NORTH_M: [f64; 4] = [14.0, 74.0, 110.0, 170.0];
/// How far apart its sections are, in metres.
const SECTION_M: f64 = 6.0;
/// How deep its roadway lies in the middle, and how high its ceiling is over that, in
/// metres.
const DEEP_M: f64 = 7.5;
const HIGH_M: f64 = 5.0;
/// How far someone may be from the height they should be at, in metres. The middle of a
/// car is a little over the road.
const HEIGHT_SLACK_M: f64 = 1.2;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 90.0;

/// What the check of tunnels measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TunnelReport {
    /// How far under the ground above it the car was in the middle, in metres.
    pub driven_under_m: f64,
    /// The farthest the car ever was from the height of the roadway, in metres.
    pub off_road_m: f64,
    /// How high over the ground whoever walked back stood over the middle, in metres.
    pub walked_over_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// How deep the roadway lies under the ground so far north of the start, in metres.
fn deep_m(north_m: f64) -> f64 {
    let [begins_m, level_m, rises_m, ends_m] = NORTH_M;
    let down = (north_m - begins_m) / (level_m - begins_m);
    let up = (ends_m - north_m) / (ends_m - rises_m);
    DEEP_M * down.min(up).clamp(0.0, 1.0)
}

impl Coast {
    /// Digs the tunnel.
    fn dig_tunnel(&mut self) {
        let [begins_m, .., ends_m] = NORTH_M;
        let steps = ((ends_m - begins_m) / SECTION_M).round();
        let mut step = 0.0;
        let mut feet = Vec::new();
        while step <= steps {
            let north_m = begins_m + SECTION_M * step;
            step += 1.0;
            let foot = |side: f64| self.place(EAST_M + side * WIDE_M * 0.5, north_m);
            feet.push((north_m, foot(-1.0), foot(1.0)));
        }
        for tile in &mut self.tiles {
            let bounds = tile.id().bounds();
            let share = |at: ow_geo::Geodetic| {
                [
                    (at.longitude_rad - bounds.west_rad) / bounds.width_rad(),
                    (at.latitude_rad - bounds.south_rad) / bounds.height_rad(),
                ]
            };
            let covered = |north_m: f64| deep_m(north_m) > HIGH_M + 0.5;
            let sections = feet.iter().map(|(north_m, left, right)| BoreSection {
                left: share(*left),
                right: share(*right),
                floor_m: coast_height_m(*north_m) - deep_m(*north_m),
                ground_m: [coast_height_m(*north_m); 2],
                is_open: !(covered(*north_m) && covered(north_m + SECTION_M)),
            });
            let bore = Bore {
                high_m: HIGH_M,
                sections: sections.collect(),
            };
            *tile = tile.clone().with_bores(vec![bore]);
        }
    }
}

/// Drives through a tunnel on `physics`, walks back over it and reports how it went, or
/// says what went wrong.
pub fn check_tunnel(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TunnelReport, String> {
    let mut coast = Coast::new()?;
    coast.dig_tunnel();
    let mut session = Session::start(physics(), coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 0.4);
    let middle_m = (NORTH_M[1] + NORTH_M[2]) * 0.5;
    let mut off_road_m = 0.0_f64;
    let mut driven_under_m = 0.0;
    session.until("driving through the tunnel", WITHIN_S, |m| {
        let road_m = coast_height_m(m.north_m) - deep_m(m.north_m);
        off_road_m = off_road_m.max((m.height_m - road_m).abs());
        if m.north_m < middle_m {
            driven_under_m = coast_height_m(m.north_m) - m.height_m;
        }
        m.north_m > NORTH_M[3] + 6.0
    })?;
    expect(off_road_m < HEIGHT_SLACK_M, || {
        format!("the car was {off_road_m:.1} m from the height of the road in the tunnel")
    })?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping", 20.0, |m| m.speed_m_s < 0.5)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("getting out", 5.0, |m| m.activity == OnFoot)?;
    // Round the open end of it, and onto the ground over its middle.
    let beside_m = EAST_M + WIDE_M;
    for (north_m, east_m) in [
        (NORTH_M[3] + 4.0, beside_m),
        (middle_m, beside_m),
        (middle_m, EAST_M),
    ] {
        let to = (east_m, north_m);
        walk_to(&mut session, "walking back over it", to, 1.5, WITHIN_S)?;
    }
    session.set(|input| input.forward = 0.0);
    let over = session.run("standing over it", 2.0)?;
    let walked_over_m = over.height_m - coast_height_m(over.north_m);
    expect(walked_over_m.abs() < 0.4, || {
        format!("not on the ground over the tunnel: {over:?}")
    })?;
    Ok(TunnelReport {
        driven_under_m,
        off_road_m,
        walked_over_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_drives_through_a_tunnel_and_people_walk_over_it() {
        let report = check_tunnel(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.driven_under_m > DEEP_M - 1.5, "{report:?}");
    }
}
