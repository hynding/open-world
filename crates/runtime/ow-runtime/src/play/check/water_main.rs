//! The headless check of water mains.
//!
//! One bursts by the edge of the road near the player and runs until somebody has
//! turned it off. A strong earthquake bursts another. With the rule off none does.

use super::medics::count;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{BurstMain, CrossingWatch, HydrantWatch, Shake};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// How long the water runs in the check, in seconds.
const RUNS_S: f64 = 8.0;
/// How strong the earthquake is, and how long the check waits for it to do its worst,
/// in seconds.
const MAGNITUDE: f64 = 7.0;
const QUAKE_WITHIN_S: f64 = 60.0;

/// How long the check waits for someone to walk round the water, in seconds.
const ROUND_WITHIN_S: f64 = 240.0;
/// The least they go out of their way, and the farthest anyone moves in one tick, both in
/// metres.
const ASIDE_M: f64 = 0.3;
const STEP_MOST_M: f64 = 0.3;

/// What the check of water mains measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterMainReport {
    /// How long after the earthquake began the main burst, in seconds.
    pub after_quake_s: f64,
    /// The farthest anyone went out of their way to go round the water, in metres.
    pub most_aside_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Has water mains burst on `physics` and reports what came of it, or says what went
/// wrong.
pub fn check_water_main(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<WaterMainReport, String> {
    let start = |enabled: f64, runs_s: f64| -> Result<Session, String> {
        let mut session = Session::start(physics(), Coast::with_crossroads()?, |config| {
            for (rule, value) in [
                ("ecology.plants", 0.0),
                ("water_main.enabled", enabled),
                ("water_main.runs_s", runs_s),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        let server = session.simulation.server_mut().ok_or("no server half")?;
        server.world_mut().insert_resource(BurstMain);
        session.run("a water main bursting", 1.0)?;
        Ok(session)
    };
    let session = start(0.0, RUNS_S)?;
    expect(count(&session, StandIn::BrokenHydrant) == 0, || {
        "a water main bursts though none should".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = start(1.0, RUNS_S)?;
    expect(count(&session, StandIn::BrokenHydrant) == 1, || {
        "no water comes up out of the road".to_owned()
    })?;
    session.run("the water running", RUNS_S)?;
    expect(count(&session, StandIn::BrokenHydrant) == 0, || {
        "the water never stops".to_owned()
    })?;

    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(Shake {
        magnitude: MAGNITUDE,
    });
    let mut after_quake_s = 0.0;
    while resource::<HydrantWatch>(&session).running == 0 {
        session.run("the ground shaking", 1.0)?;
        after_quake_s += 1.0;
        expect(after_quake_s < QUAKE_WITHIN_S, || {
            "a strong earthquake burst no water main".to_owned()
        })?;
    }
    frames += session.frames;
    drop(session);

    let mut session = start(1.0, ROUND_WITHIN_S)?;
    let mut waited_s = 0.0;
    let mut people: CrossingWatch = resource(&session);
    while people.most_aside_m < ASIDE_M {
        session.run("people walking by", 1.0)?;
        waited_s += 1.0;
        people = resource(&session);
        expect(waited_s < ROUND_WITHIN_S, || {
            format!("nobody walked round the water: {people:?}")
        })?;
    }
    expect(people.largest_step_m < STEP_MOST_M, || {
        format!("someone jumped aside: {people:?}")
    })?;
    frames += session.frames;
    Ok(WaterMainReport {
        after_quake_s,
        most_aside_m: people.most_aside_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn water_mains_burst_on_the_null_engine() {
        let report = check_water_main(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.after_quake_s >= 2.0, "{report:?}");
    }
}
