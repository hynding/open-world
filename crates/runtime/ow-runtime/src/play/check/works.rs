//! The headless check of road works.
//!
//! A lane of the made-up main road is closed by cones, a barrier and a sign.
//! Cars slow down and go by in the lane beside, and none is ever inside. The
//! crew goes home in the evening, a cone that is kicked falls over, and with
//! the rule off there are no works.

use super::strike::resource;
use super::traversal::walk_to;
use super::{BUS_ROAD_EAST_M, Coast, Session, expect};
use crate::play::WorksWatch;
use ow_math::Transform;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// How long the traffic is watched, in seconds.
const WATCHED_S: u32 = 90;

/// What the check of road works measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorksReport {
    /// How many cones, barriers and signs stood there.
    pub loose: usize,
    /// How many seconds a car was beside the works.
    pub beside_s: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the cones are now, in metres east and north of the start.
fn cones(session: &Session) -> Result<Vec<(Transform, f64, f64)>, String> {
    let world = session.simulation.server().ok_or("no server half")?.world();
    let at: Vec<Transform> = world
        .iter::<Appearance>()
        .filter(
            |(_, look)| matches!(look, Appearance::Figure { kind, .. } if *kind == StandIn::Cone),
        )
        .filter_map(|(entity, _)| world.get::<Transform>(entity).copied())
        .collect();
    let places: Vec<_> = at
        .iter()
        .map(|at| ow_geo::Geodetic::from_ecef(at.translation))
        .collect();
    let places = session.around(&places);
    Ok(at
        .into_iter()
        .zip(places)
        .map(|(at, (east_m, north_m))| (at, east_m, north_m))
        .collect())
}

/// Has a lane closed on `physics` and reports how it went, or says what went
/// wrong.
pub fn check_works(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WorksReport, String> {
    let start = |hour: f64, enabled: f64| {
        let coast = {
            let mut coast = Coast::new()?;
            coast.bus_road = true;
            coast
        };
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("works.share", 1.0),
                ("works.enabled", enabled),
                // Whatever day it is, the crew has work to do.
                ("works.days_a_week", 7.0),
                ("time.fixed_hour", hour),
                ("traffic.density", 2.0),
                ("traffic.parked_share", 0.0),
                ("ecology.plants", 0.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        session.run("the works being set up", 2.0)?;
        Ok::<Session, String>(session)
    };
    let none = start(10.0, 0.0)?;
    let watch: WorksWatch = resource(&none);
    expect(watch.sites.is_empty() && watch.renewed.is_empty(), || {
        format!("there are works with the rule off: {watch:?}")
    })?;
    let night = start(22.0, 1.0)?;
    let watch: WorksWatch = resource(&night);
    expect(watch.sites.len() == 1 && watch.crew == 0, || {
        format!("the crew works at night: {watch:?}")
    })?;
    let mut frames = none.frames + night.frames;
    drop((none, night));

    let mut session = start(10.0, 1.0)?;
    let watch: WorksWatch = resource(&session);
    expect(
        watch.sites.len() == 1 && watch.loose >= 10 && watch.crew == 3,
        || format!("no lane is closed: {watch:?}"),
    )?;
    // Every road has works every week here, so last week's asphalt lies there too, in one
    // stretch for each lane that had them.
    expect(
        !watch.renewed.is_empty() && watch.renewed.iter().all(|(_, pieces)| *pieces > 0),
        || format!("earlier works have left nothing new: {watch:?}"),
    )?;
    let loose = watch.loose;
    let mut beside_s = 0;
    for _ in 0..WATCHED_S {
        session.run("the traffic going by", 1.0)?;
        let watch: WorksWatch = resource(&session);
        expect(watch.inside == 0, || {
            format!("a car drove into the works: {watch:?}")
        })?;
        beside_s += u32::from(watch.beside > 0);
    }
    expect(beside_s >= 5, || {
        format!("hardly a car went by the works: {beside_s} s")
    })?;

    // They stand by themselves, and a kick knocks one over.
    let standing = cones(&session)?;
    let upright = |at: &Transform| {
        let up = ow_geo::LocalFrame::at_ecef(at.translation).up;
        at.rotation.rotate(ow_math::Vec3::Y).as_dvec3().dot(up)
    };
    expect(standing.iter().all(|(at, ..)| upright(at) > 0.95), || {
        "a cone does not stand by itself".to_owned()
    })?;
    if physics().capabilities().collisions {
        let nearest = standing
            .iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("no cone")?;
        let (east_m, north_m) = (nearest.1, nearest.2);
        // From the pavement on its own side of the road.
        let side = (east_m - BUS_ROAD_EAST_M).signum();
        walk_to(
            &mut session,
            "walking to a cone",
            (east_m + side * 1.3, north_m),
            0.5,
            60.0,
        )?;
        session.set(|input| input.use_presses += 1);
        session.run("kicking it", 2.0)?;
        let moved = cones(&session)?
            .iter()
            .zip(&standing)
            .filter(|(now, was)| now.0.translation.distance(was.0.translation) > 0.4)
            .count();
        expect(moved >= 1, || {
            "the cone does not move when kicked".to_owned()
        })?;
    }
    frames += session.frames;
    Ok(WorksReport {
        loose,
        beside_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_lane_is_closed_and_cars_go_by() {
        let report = check_works(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.beside_s >= 5, "{report:?}");
    }
}
