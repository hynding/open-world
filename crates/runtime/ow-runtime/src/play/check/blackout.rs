//! The headless check of a power cut.
//!
//! The power goes while a player rides the big wheel. The wheel stops
//! with the player in the air, and the standby engine brings them down
//! when they ask. The power comes back, and the wheel turns again. At a
//! crossing with lights the lights go out, and drivers take turns. With
//! cuts switched off nothing happens.

use super::wheel::{ask, put_wheel, watch};
use super::{Coast, Session, expect};
use crate::play::server::TrafficWatch;
use crate::play::{Blackout, PlayConfig, PowerWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long the power is off while the player hangs in the air, in
/// seconds.
const CUT_S: f64 = 100.0;
/// How long the traffic is watched without lights, in seconds.
const DARK_S: f64 = 45.0;

/// What the check of a power cut measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlackoutReport {
    /// How high the rider was when the wheel had stopped, in metres over
    /// its foot.
    pub stuck_at_m: f64,
    /// How long the standby engine took to bring them down, in seconds.
    pub brought_down_s: f64,
    /// How many cars crossed the junctions with the lights out.
    pub crossed_dark: u32,
    /// How many of those had stopped at the line first.
    pub took_turns: u32,
    /// How many frames the session took.
    pub frames: u32,
}

fn seen<T: Copy + Default + ow_entity::Component>(session: &Session) -> T {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<T>())
        .copied()
        .unwrap_or_default()
}

/// Has the mains go off for a while.
pub(super) fn cut(session: &mut Session, seconds: f64) -> Result<(), String> {
    session
        .simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Blackout { seconds });
    Ok(())
}

/// Cuts the power on the adapters `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_blackout(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<BlackoutReport, String> {
    use PlayerActivity::{OnFoot, OnWheel};
    let session = |coast: Coast, rules: &[(&str, f64)]| -> Result<Session, String> {
        let mut wheeled = PlayConfig::free_play(coast.start, 0.0);
        put_wheel(&mut wheeled, &coast);
        Session::start(physics(), coast, |config| {
            config.wheels = wheeled.wheels;
            config.set_local_hour(12.0);
            for (name, value) in [("time.fixed_hour", 12.0), ("traffic.density", 3.0)]
                .iter()
                .chain(rules)
            {
                let _ = config.rules.set(name, *value);
            }
        })
    };
    let mut town = session(Coast::new()?, &[])?;
    ask(&mut town)?;
    town.until("waiting for a car", 40.0, |m| m.activity == OnWheel)?;
    town.until("going up", 20.0, |m| m.above_m > 8.0)?;
    cut(&mut town, CUT_S)?;
    let stuck = town.run("the wheel stopping", 6.0)?;
    let still = town.run("hanging there", 3.0)?;
    let told = town.status();
    let power: PowerWatch = seen(&town);
    expect(power.off && power.cuts == 1, || {
        format!("the power is not off: {power:?}")
    })?;
    expect(
        stuck.activity == OnWheel
            && stuck.above_m > 5.0
            && (stuck.above_m - still.above_m).abs() < 0.01
            && !told.power_on
            && told.wheels.iter().all(|wheel| !wheel.powered),
        || format!("the wheel did not stop with the power: {stuck:?} then {still:?}"),
    )?;

    // Down on the standby engine.
    town.set(|input| input.use_presses += 1);
    let asked = town.frames;
    town.until("being brought down", 80.0, |m| m.activity == OnFoot)?;
    let brought_down_s = f64::from(town.frames - asked) / super::RATE_HZ;
    town.run("at the foot of a dead wheel", 1.0)?;
    let prompt = town.status().prompt;
    expect(prompt.contains("no power"), || {
        format!("a wheel with no power says {prompt:?}")
    })?;
    let mut left_s = CUT_S;
    while seen::<PowerWatch>(&town).off && left_s > 0.0 {
        town.run("waiting for the power", 1.0)?;
        left_s -= 1.0;
    }
    town.run("the wheel setting off again", 1.0)?;
    let power: PowerWatch = seen(&town);
    expect(
        !power.off && town.status().power_on && watch(&town).wheels[0].rate_rad_s > 0.0,
        || format!("the power did not come back: {power:?}"),
    )?;
    let frames = town.frames;

    // A crossing with lights, watched from the start of a cut.
    let mut roads = session(Coast::with_crossroads()?, &[])?;
    roads.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    roads.run("the roads filling", 10.0)?;
    cut(&mut roads, DARK_S * 2.0)?;
    let begun: TrafficWatch = seen(&roads);
    roads.run("traffic without lights", DARK_S)?;
    let ended: TrafficWatch = seen(&roads);
    let (crossed_dark, took_turns) = (ended.crossed - begun.crossed, ended.let_go - begun.let_go);
    expect(
        ended.lights == 4 && crossed_dark >= 5 && took_turns >= 5,
        || {
            format!(
                "traffic stood still without lights: {crossed_dark} crossed, {took_turns} in turn"
            )
        },
    )?;

    // Kept on by the rules.
    let mut kept = session(Coast::new()?, &[("power.cuts_enabled", 0.0)])?;
    kept.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    cut(&mut kept, CUT_S)?;
    kept.run("nothing happening", 0.5)?;
    expect(!seen::<PowerWatch>(&kept).off, || {
        "the power was cut though the rules say it is not to be".to_owned()
    })?;

    Ok(BlackoutReport {
        stuck_at_m: stuck.above_m,
        brought_down_s,
        crossed_dark,
        took_turns,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_power_cut_stops_the_wheel_and_darkens_the_lights_until_it_ends() {
        let report = check_blackout(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.brought_down_s > 5.0, "{report:?}");
        assert!(report.took_turns <= report.crossed_dark, "{report:?}");
    }
}
