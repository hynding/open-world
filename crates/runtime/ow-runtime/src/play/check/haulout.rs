//! The headless check of sea lions on the beach.
//!
//! A few lie on the sand of the made-up coast at night. A player who walks up to
//! them has them go down to the water and swim off, and they do not come back while
//! the player is there. With the rule off the beach is empty.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::HauloutWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The longest a player may walk to them, and they may take to be gone, in seconds.
const WALKS_WITHIN_S: f64 = 200.0;
const GONE_WITHIN_S: f64 = 90.0;
/// How often it is looked how things stand, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;

/// What the check of sea lions on the beach measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HauloutReport {
    /// How many lay there.
    pub lay: usize,
    /// How near the player came before they went, in metres.
    pub came_within_m: f64,
    /// How long they took to be gone, in seconds.
    pub gone_after_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn on_the_beach(physics: Box<dyn PhysicsPort>, share: f64) -> Result<Session, String> {
    let coast = Coast::new()?;
    let beach = coast.place(0.0, -45.0);
    let mut session = Session::start(physics, coast, |config| {
        config.start = beach;
        for (rule, value) in [
            ("haulout.beach_share", share),
            ("time.fixed_hour", 3.0),
            ("rescue.calls_an_hour", 0.0),
            ("wildlife.density", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the beach", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("looking along the beach", 3.0)?;
    Ok(session)
}

/// Walks up to sea lions on `physics` and reports how they took it, or says what
/// went wrong.
pub fn check_haulout(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HauloutReport, String> {
    let session = on_the_beach(physics(), 0.0)?;
    let none: HauloutWatch = resource(&session);
    expect(none.places.is_empty(), || {
        format!("sea lions lie where none are to: {none:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = on_the_beach(physics(), 1.0)?;
    let mut here = session.run("looking for them", 0.1)?;
    let watch: HauloutWatch = resource(&session);
    let lay = watch.places.len();
    expect(lay > 0 && watch.leaving == 0, || {
        format!("no sea lions lie on the beach: {watch:?}")
    })?;
    let (mut came_within_m, mut walked_s) = (f64::MAX, 0.0);
    while resource::<HauloutWatch>(&session).leaving == 0 {
        let watch: HauloutWatch = resource(&session);
        let (away_m, east_m, north_m) = watch
            .places
            .iter()
            .map(|place| session.frame.to_local(place.to_ecef()))
            .map(|at| (at.x - here.east_m, -at.z - here.north_m))
            .map(|(east_m, north_m)| (east_m.hypot(north_m), east_m, north_m))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .ok_or("they are gone before anyone came")?;
        came_within_m = came_within_m.min(away_m);
        session.set(|input| {
            input.heading_rad = east_m.atan2(north_m) as f32;
            input.forward = 1.0;
        });
        here = session.run("walking up to them", LOOKS_EVERY_S)?;
        walked_s += LOOKS_EVERY_S;
        expect(walked_s < WALKS_WITHIN_S, || {
            format!("the player is still {away_m:.0} m from them")
        })?;
    }
    session.set(|input| input.forward = 0.0);
    let mut gone_after_s = 0.0;
    while resource::<HauloutWatch>(&session).leaving > 0 {
        session.run("watching them go", LOOKS_EVERY_S)?;
        gone_after_s += LOOKS_EVERY_S;
        expect(gone_after_s < GONE_WITHIN_S, || {
            format!(
                "they are still about: {:?}",
                resource::<HauloutWatch>(&session)
            )
        })?;
    }
    let watch: HauloutWatch = resource(&session);
    expect(watch.swam_off > 0, || format!("none swam off: {watch:?}"))?;
    session.run("the beach staying empty", 5.0)?;
    frames += session.frames;
    Ok(HauloutReport {
        lay,
        came_within_m,
        gone_after_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn sea_lions_leave_the_beach_to_whoever_walks_up_on_the_null_engine() {
        let report = check_haulout(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.came_within_m > 8.0, "{report:?}");
        assert!(report.gone_after_s > 3.0, "{report:?}");
    }
}
