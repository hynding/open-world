//! A player runs laps on a running track of the map, among others who do.

use super::{Coast, Session, expect};
use crate::play::LapWatch;
use ow_built::PavedKind;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the middle of the track is, in metres east and north of the start, and how long and
/// wide it is, in metres.
const TRACK_M: (f64, f64) = (-34.0, -5.0);
const SIZE_M: (f64, f64) = (44.0, 28.0);
/// How far in from its outer edge the player runs, in metres.
const RUNS_IN_M: f64 = 2.0;
/// How many corners the player's way round has.
const CORNERS: u32 = 16;

/// What the check of the laps measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LapReport {
    /// How many people ran on the track beside the player.
    pub runners: usize,
    /// How many laps the player ran, and how long the last took, in seconds.
    pub laps: (u32, f64),
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> LapWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<LapWatch>())
        .copied()
        .unwrap_or_default()
}

fn beside(physics: Box<dyn PhysicsPort>, rules: &[(&str, f64)]) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.grounds.push((PavedKind::Track, TRACK_M, SIZE_M));
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("laps.in_use_share", 1.0);
        for (name, value) in rules {
            let _ = config.rules.set(name, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("people coming to the track", 1.0)?;
    Ok(session)
}

/// Runs two laps on the adapters `physics` makes and reports how it went, or says what went
/// wrong.
pub fn check_laps(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LapReport, String> {
    let mut session = beside(physics(), &[])?;
    let first = watch(&session);
    expect(first.running.0 == 1 && first.running.1 >= 1, || {
        format!("nobody runs on the track: {first:?}")
    })?;
    // On at its south side, over the line at its east side, and twice round.
    let from = CORNERS * 3 / 4;
    for corner in from..=from + CORNERS * 9 / 4 + 1 {
        let turn = f64::from(corner) / f64::from(CORNERS) * std::f64::consts::TAU;
        let at = (
            TRACK_M.0 + (SIZE_M.0 * 0.5 - RUNS_IN_M) * turn.cos(),
            TRACK_M.1 + (SIZE_M.1 * 0.5 - RUNS_IN_M) * turn.sin(),
        );
        super::traversal::walk_to(&mut session, "running a lap", at, 1.5, 40.0)?;
    }
    let seen = watch(&session);
    let report = LapReport {
        runners: first.running.1,
        laps: seen.laps,
        frames: session.frames,
    };
    expect(seen.laps.0 == 2 && seen.laps.1 > 8.0, || {
        format!("the laps were not timed: {report:?}")
    })?;
    let prompt = session.status().prompt;
    expect(prompt.starts_with("Lap: "), || {
        format!("the player was not told their time: {prompt:?}")
    })?;
    // Nobody runs by night, nor where the rules say so.
    for rules in [[("time.fixed_hour", 23.0)], [("laps.enabled", 0.0)]] {
        let seen = watch(&beside(physics(), &rules)?);
        expect(seen.running == (0, 0), || {
            format!("there are runners with {rules:?}: {seen:?}")
        })?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_runs_two_laps_among_others() {
        check_laps(|| Box::new(NullPhysics::new())).unwrap();
    }
}
