//! The headless check of a driver who comes along a street the wrong way.
//!
//! They come toward the player who stands in the street, brake before them, turn round and
//! stand at the side.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, STREET_NORTH_M, Session, expect};
use crate::play::server::{Surprise, SurpriseWatch};
use ow_geo::LocalFrame;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// What the check of the driver measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AstrayReport {
    /// How far before the player they came to a stand, in metres.
    pub stopped_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Has a driver come toward a player on `physics` and reports how it went, or says what went
/// wrong.
pub fn check_astray(physics: Box<dyn PhysicsPort>) -> Result<AstrayReport, String> {
    let coast = Coast::with_town()?;
    let frame = LocalFrame::at(coast.start);
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("conflict.enabled", 0.0),
            ("ecology.plants", 0.0),
            ("wrong_way.every_s", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(
        &mut session,
        "walking into the street",
        (0.0, STREET_NORTH_M),
        0.5,
        30.0,
    )?;
    if let Some(server) = session.simulation.server_mut() {
        server.world_mut().insert_resource(Surprise::WrongWay);
    }
    let watch = |session: &Session| resource::<SurpriseWatch>(session).wrong_way;
    session.run("a driver turning in", 0.5)?;
    let first = watch(&session).ok_or("nobody came the wrong way")?;
    expect(!first.3 && first.2 > 5.0, || {
        format!("they do not come along: {first:?}")
    })?;
    let mut closest_m = f64::MAX;
    for _ in 0..80 {
        let here = session.run("waiting for them", 0.25)?;
        let Some((at, ..)) = watch(&session) else {
            return Err("they are gone again".to_owned());
        };
        let at = frame.to_local(at.to_ecef());
        let away_m = (at.x - here.east_m).hypot(-at.z - here.north_m);
        closest_m = closest_m.min(away_m);
        let turned = resource::<SurpriseWatch>(&session).turned_round;
        if turned == 1 {
            break;
        }
    }
    let last = watch(&session).ok_or("they are gone")?;
    let off_rad = ow_math::wrap_angle(last.1 - first.1).abs();
    expect(off_rad > 3.0 && last.2 == 0.0, || {
        format!("they did not turn round: {first:?} {last:?}")
    })?;
    expect((4.0..30.0).contains(&closest_m), || {
        format!("they stopped {closest_m:.1} m off")
    })?;
    let up = session.run("standing there", 0.2)?;
    expect(up.health > 0.99, || format!("the player is hurt: {up:?}"))?;
    Ok(AstrayReport {
        stopped_m: closest_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_driver_who_comes_the_wrong_way_brakes_and_turns_round() {
        let report = check_astray(Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.stopped_m > 5.0, "{report:?}");
    }
}
