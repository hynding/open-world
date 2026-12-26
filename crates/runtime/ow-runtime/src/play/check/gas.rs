//! The headless check of gas mains.
//!
//! One leaks under the road near the player, who smells it. It catches fire, hurts the
//! player when they walk into the flame and leaves them on their feet, and a fire crew
//! shuts it off. With the rule off none leaks.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{BrigadeWatch, GasWatch, LeakGas};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// The longest it may take from the first smell until it is shut off and the engine has
/// gone, in seconds.
const OVER_WITHIN_S: f64 = 300.0;

/// What the check of gas mains measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasReport {
    /// The health the flame left the player, as a share of all of it.
    pub health_left: f64,
    /// How long it was from the first smell until a crew had shut it off, in seconds.
    pub shut_off_after_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn start(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_crossroads()?, |config| {
        for (rule, value) in [
            ("gas.enabled", enabled),
            ("gas.lights_a_minute", 0.0),
            ("gas.smelt_within_m", 200.0),
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            // Time enough to walk there first.
            ("brigade.sets_out_after_s", 60.0),
            ("brigade.reported_within_m", 200.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("traffic.parked_share", 0.0),
            ("time.fixed_hour", 14.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    // Cars come onto the roads.
    session.run("waiting for the roads", 5.0)?;
    ask(&mut session, LeakGas::Leak)?;
    session.run("gas leaking", 1.0)?;
    Ok(session)
}

fn ask(session: &mut Session, what: LeakGas) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(what);
    Ok(())
}

/// Has a gas main leak and burn on `physics` and reports what came of it, or says what
/// went wrong.
pub fn check_gas(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<GasReport, String> {
    let session = start(physics(), 0.0)?;
    expect(resource::<GasWatch>(&session).leaking == 0, || {
        "gas leaks though none should".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = start(physics(), 1.0)?;
    let watch: GasWatch = resource(&session);
    expect(
        (watch.leaking, watch.burning) == (1, 0) && count(&session, StandIn::GasLeak) == 1,
        || format!("no gas comes out of the road: {watch:?}"),
    )?;
    let told = session.status().prompt;
    expect(told.contains("smell gas"), || {
        format!("nobody says that it smells of gas: {told:?}")
    })?;
    let mut waited_s = 1.0;

    ask(&mut session, LeakGas::Light)?;
    session.run("gas catching fire", 1.0)?;
    waited_s += 1.0;
    let watch: GasWatch = resource(&session);
    expect(
        watch.burning == 1
            && count(&session, StandIn::GasFlame) == 1
            && count(&session, StandIn::GasLeak) == 0,
        || format!("the gas does not burn: {watch:?}"),
    )?;

    let place = watch.place.ok_or("nobody knows where the gas is")?;
    let frame = ow_geo::LocalFrame::at(session.coast.place(0.0, 0.0));
    let to = frame.to_local(place.to_ecef());
    let before = session.frames;
    walk_to(
        &mut session,
        "walking into the flame",
        (to.x, -to.z),
        1.5,
        60.0,
    )?;
    session.run("standing in it", 30.0)?;
    waited_s += f64::from(session.frames - before) / super::RATE_HZ;
    let status = session.status();
    let health_left = f64::from(status.health);
    expect(health_left < 0.5 && health_left > 0.0, || {
        format!("standing in the flame left {health_left} of the player's health")
    })?;

    let mut shut_off_after_s = 0.0;
    loop {
        let watch: BrigadeWatch = resource(&session);
        if resource::<GasWatch>(&session).leaking == 0 && shut_off_after_s <= 0.0 {
            shut_off_after_s = waited_s;
        }
        if shut_off_after_s > 0.0 && watch.engine.is_none() {
            break;
        }
        expect(waited_s < OVER_WITHIN_S, || {
            format!("it is not over after {waited_s} s: {watch:?}")
        })?;
        session.run("the fire brigade at work", 0.5)?;
        waited_s += 0.5;
    }
    let watch: GasWatch = resource(&session);
    expect(
        watch.shut_off == 1 && count(&session, StandIn::GasFlame) == 0,
        || format!("no crew shut it off: {watch:?}"),
    )?;
    frames += session.frames;
    Ok(GasReport {
        health_left,
        shut_off_after_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn gas_leaks_burns_and_is_shut_off_on_the_null_engine() {
        let report = check_gas(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.shut_off_after_s > 25.0, "{report:?}");
    }
}
