//! The headless check of a dust devil that goes over a player and over what lies loose.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::HaulWatch;
use crate::play::server::{RaiseWhirl, WhirlWatch};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// What the check of a dust devil measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WhirlReport {
    /// How high it threw something loose, in metres; 0 where nothing is solid.
    pub threw_up_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn raise(session: &mut Session, at: Geodetic) {
    if let Some(server) = session.simulation.server_mut() {
        server.world_mut().insert_resource(RaiseWhirl(at));
    }
}

/// How high each loose thing is over the start, in metres.
fn heights(session: &Session) -> Vec<f64> {
    let loose = resource::<HaulWatch>(session).loose;
    let up = |at: &Geodetic| session.frame.to_local(at.to_ecef()).y;
    loose.iter().map(up).collect()
}

/// Has a dust devil go over a player and what lies about on `physics` and reports how it went,
/// or says what went wrong.
pub fn check_whirls(physics: Box<dyn PhysicsPort>) -> Result<WhirlReport, String> {
    let is_solid = physics.capabilities().collisions;
    let coast = Coast::new()?;
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let stands = session.run("standing there", 1.0)?;
    let (east, south) = (stands.east_m, -stands.north_m);
    let here = Geodetic::from_ecef(session.frame.to_world(DVec3::new(east, 0.0, south)));
    let here = Geodetic::new(here.latitude_rad, here.longitude_rad, stands.height_m);
    raise(&mut session, here);
    let pushed = session.run("the dust devil coming", 1.0)?;
    let told = session.status().prompt;
    expect(told.contains("dust devil"), || {
        format!("whoever stands in one is told {told:?}")
    })?;
    expect(pushed.health > 0.99, || format!("hurt by dust: {pushed:?}"))?;
    let mut threw_up_m: f64 = 0.0;
    if is_solid {
        let loose = resource::<HaulWatch>(&session).loose;
        // The last are the balls; the crates are too heavy for it.
        let ball = *loose.last().ok_or("nothing lies loose")?;
        let before = heights(&session);
        raise(&mut session, ball);
        for _ in 0..90 {
            session.step()?;
            let now = heights(&session);
            let up = now.iter().zip(&before).map(|(now, before)| now - before);
            threw_up_m = up.fold(threw_up_m, f64::max);
        }
        let watch = resource::<WhirlWatch>(&session);
        expect(
            watch.thrown > 0 && (0.15..8.0).contains(&threw_up_m),
            || format!("thrown {threw_up_m:.2} m up: {watch:?}"),
        )?;
    }
    let watch = resource::<WhirlWatch>(&session);
    expect(watch.caught == 1, || {
        format!("told more than once: {watch:?}")
    })?;
    Ok(WhirlReport {
        threw_up_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_stands_in_a_dust_devil_is_told_so_once() {
        check_whirls(Box::new(ow_null::NullPhysics::new())).unwrap();
    }
}
