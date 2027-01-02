//! The headless check of fire engines.
//!
//! Trees in a grove beside a main road are set alight. A fire engine comes with its
//! siren on, its crew hose the trees until none burns, and it drives off. With the
//! rule off nobody comes.

use super::medics::count;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{BrigadeWatch, DamageWatch, Ignite};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// How far north of the start the middle of the grove is, in metres.
const GROVE_NORTH_M: f64 = 92.0;
/// The longest it may take from the first tree alight until all are out and the
/// engine has gone, in seconds.
const OVER_WITHIN_S: f64 = 240.0;

/// What the check of fire engines measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrigadeReport {
    /// How long the engine took to come after the first tree was alight, in seconds.
    pub came_after_s: f64,
    /// How long it was until nothing burnt, in seconds.
    pub out_after_s: f64,
    /// How many trees the crew put out.
    pub put_out: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts by a burning grove at the roads that meet.
fn by_the_fire(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<Session, String> {
    let mut coast = Coast::with_crossroads()?;
    coast.grove_north_m = Some(GROVE_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("brigade.enabled", enabled),
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("fire.spread_scale", 0.0),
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
    for east_m in [-10.0, 0.0, 10.0] {
        let at = session.coast.place(east_m, GROVE_NORTH_M);
        let server = session.simulation.server_mut().ok_or("no server half")?;
        server
            .world_mut()
            .insert_resource(Ignite { at, within_m: 9.0 });
        session.run("a tree catching fire", 1.0)?;
    }
    let burning = resource::<DamageWatch>(&session).burning;
    expect(burning == 3, || format!("{burning} trees burn and not 3"))?;
    Ok(session)
}

/// Has a fire put out on `physics` and reports how that went, or says what went
/// wrong.
pub fn check_brigade(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BrigadeReport, String> {
    let mut session = by_the_fire(physics(), 0.0)?;
    session.run("nobody coming", 20.0)?;
    let none: BrigadeWatch = resource(&session);
    expect(none == BrigadeWatch::default(), || {
        format!("a fire engine is about though none is to come: {none:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = by_the_fire(physics(), 1.0)?;
    let (mut came_after_s, mut out_after_s, mut waited_s) = (0.0, 0.0, 0.0);
    let (mut hurried, mut stood, mut hosed) = (0, 0, 0);
    loop {
        session.run("the fire brigade at work", 0.25)?;
        waited_s += 0.25;
        let watch: BrigadeWatch = resource(&session);
        hurried += count(&session, StandIn::FireEngineHurrying);
        stood += count(&session, StandIn::FireEngineThere);
        hosed += count(&session, StandIn::Hosing);
        if watch.arrived > 0 && came_after_s <= 0.0 {
            came_after_s = waited_s;
        }
        if resource::<DamageWatch>(&session).burning == 0 && out_after_s <= 0.0 {
            out_after_s = waited_s;
        }
        if out_after_s > 0.0 && watch.engine.is_none() {
            break;
        }
        expect(waited_s < OVER_WITHIN_S, || {
            format!("the fire is not over after {waited_s} s: {watch:?}")
        })?;
    }
    let watch: BrigadeWatch = resource(&session);
    expect(hurried > 0 && stood > 0 && hosed > 0, || {
        format!("hurried {hurried}, stood {stood}, hosed {hosed}: {watch:?}")
    })?;
    expect(count(&session, StandIn::Hosing) == 0, || {
        "the crew is still about".to_owned()
    })?;
    frames += session.frames;
    Ok(BrigadeReport {
        came_after_s,
        out_after_s,
        put_out: watch.put_out,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_fire_engine_puts_out_burning_trees_on_the_null_engine() {
        let report = check_brigade(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.put_out, 3, "{report:?}");
    }
}
