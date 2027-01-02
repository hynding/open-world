//! The headless check of gas that goes off.
//!
//! Gas leaks for a while with the player a few metres off. When it is lit it goes off:
//! the player is thrown down and gets up again with some health left, the ground shakes
//! for a moment, it is heard, and a crater is left round the flame. With the rule off
//! the same gas only burns.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Moment, Session, expect};
use crate::play::{BlastWatch, GasWatch, LeakGas, NoiseWatch};
use ow_geo::LocalFrame;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;
use ow_weather::WeatherKind;

/// How far from the gas the player waits, in metres, and how exactly.
const STANDS_M: f64 = 8.0;
const WITHIN_M: f64 = 1.0;
/// How long the gas gathers, in seconds, once the player is there.
const GATHERS_S: f64 = 20.0;
/// How soon the player has to be back on their feet, in seconds.
const UP_WITHIN_S: f64 = 25.0;

/// What the check of gas that goes off measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlastReport {
    /// How far the player was thrown, in metres.
    pub thrown_m: f64,
    /// The health it left them, as a share of all of it.
    pub health_left: f64,
    /// How fast the ground shook where they stood, in metres per second.
    pub shook_m_s: f64,
    /// How far across the crater is, in metres.
    pub crater_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session in which gas has gathered and is about to be lit, with the player near it.
fn start(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<(Session, Moment), String> {
    let mut session = Session::start(physics, Coast::with_crossroads()?, |config| {
        for (rule, value) in [
            ("blast.enabled", enabled),
            ("blast.gathers_after_s", GATHERS_S * 0.5),
            ("blast.full_after_s", GATHERS_S),
            ("gas.lights_a_minute", 0.0),
            ("brigade.enabled", 0.0),
            ("emergency.calls_an_hour", 0.0),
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
    session.run("waiting for the roads", 5.0)?;
    ask(&mut session, LeakGas::Leak)?;
    let here = session.run("gas leaking", 1.0)?;
    let place = resource::<GasWatch>(&session)
        .place
        .ok_or("nobody knows where the gas is")?;
    let frame = LocalFrame::at(session.coast.place(0.0, 0.0));
    let gas = frame.to_local(place.to_ecef());
    let near = gas
        + DVec3::new(here.east_m - gas.x, 0.0, -here.north_m - gas.z).normalize_or(DVec3::X)
            * STANDS_M;
    walk_to(
        &mut session,
        "walking up to the gas",
        (near.x, -near.z),
        WITHIN_M,
        60.0,
    )?;
    let stood = session.run("gas gathering", GATHERS_S)?;
    ask(&mut session, LeakGas::Light)?;
    Ok((session, stood))
}

fn ask(session: &mut Session, what: LeakGas) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(what);
    Ok(())
}

/// Has gas gather and go off on `physics` and reports what came of it, or says what went
/// wrong.
pub fn check_blast(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BlastReport, String> {
    let (mut session, _) = start(physics(), 0.0)?;
    session.run("gas catching fire", 2.0)?;
    let watch: BlastWatch = resource(&session);
    let gas: GasWatch = resource(&session);
    expect(
        watch.blasts == 0 && gas.burning == 1 && session.status().health > 0.99,
        || format!("it goes off though it should not: {watch:?}, {gas:?}"),
    )?;
    let mut frames = session.frames;
    drop(session);

    // Without collisions nobody can tumble: they go down where they stand.
    let can_tumble = physics().capabilities().collisions;
    let (mut session, stood) = start(physics(), 1.0)?;
    let (mut shook_m_s, mut waited_s) = (0.0_f64, 0.0);
    while waited_s < 2.0 {
        session.run("the gas going off", 0.1)?;
        waited_s += 0.1;
        shook_m_s = shook_m_s.max(f64::from(session.status().shaking_m_s));
    }
    let watch: BlastWatch = resource(&session);
    let gas: GasWatch = resource(&session);
    let crater_m = watch.craters.first().map_or(0.0, |(_, across_m)| *across_m);
    expect(
        watch.blasts == 1
            && gas.burning == 1
            && crater_m > 1.0
            && count(&session, StandIn::Hole) == 1,
        || format!("it leaves no crater with a flame in it: {watch:?}, {gas:?}"),
    )?;
    expect(shook_m_s > 0.05, || {
        format!("the ground shakes at only {shook_m_s} m/s")
    })?;
    let heard = resource::<NoiseWatch>(&session);
    expect(heard.made.get(&NoiseKind::Blast) == Some(&1), || {
        format!("it is not heard once: {:?}", heard.made)
    })?;
    let lies = session.run("lying there", 1.0)?;
    let (thrown_m, health_left) = (lies.distance_m(&stood), lies.health);
    expect(
        (thrown_m > 0.8 || !can_tumble) && health_left > 0.0 && health_left < 0.95,
        || format!("the player was thrown {thrown_m:.1} m and has {health_left:.2} left"),
    )?;
    session.until("on their feet again", UP_WITHIN_S, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the ground lying still", 1.0)?;
    expect(session.status().shaking_m_s <= 0.0, || {
        "the ground does not stop shaking".to_owned()
    })?;
    frames += session.frames;
    Ok(BlastReport {
        thrown_m,
        health_left,
        shook_m_s,
        crater_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn gathered_gas_goes_off_on_the_null_engine() {
        let report = check_blast(|| Box::new(NullPhysics::new())).unwrap();
        assert!((1.5..5.0).contains(&report.crater_m), "{report:?}");
    }
}
