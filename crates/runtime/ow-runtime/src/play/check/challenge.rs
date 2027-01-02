//! The headless check of a timed challenge.
//!
//! The scenario puts a bicycle out and stands a marker at the next place
//! to go. The
//! player gets on, rides the wrong way, leaves the bicycle and runs out of
//! time; the bicycle goes back, the challenge begins again, and the second
//! attempt earns a medal. A second check has a scenario's script fail an
//! attempt itself, by what it kept between calls.

use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::ServerPorts;
use ow_math::{DVec3, Transform};
use ow_port_physics::PhysicsPort;
use ow_port_script::ScriptPort;
use ow_scenario::{Medal, Scenario};
use ow_session::{Appearance, PlayerActivity, PrimitiveShape};

/// Where the scenario puts its bicycle: metres east and north of the
/// start.
const BICYCLE_AT_M: (f64, f64) = (14.0, -8.0);
/// Where the finish is, the same way.
const FINISH_AT_M: (f64, f64) = (14.0, 60.0);

/// A scenario whose script counts the seconds of an attempt, fails the
/// first one on the third second and passes the second. It is written for
/// the Rhai adapter.
pub const KEEPER_RUN: &str = "\
scenario keeper-run
title Second time lucky
script
fn start() {
    say(\"Hold on.\");
}

fn tick(seconds) {
    if step() == 2 {
        let held = kept(\"held\");
        if type_of(held) != \"i64\" { held = 0; }
        keep(\"held\", held + 1);
        if held + 1 == 3 && money() < 30000 {
            fail(\"You let go.\");
        }
    }
}

fn again() {
    give_money(10000);
}

fn held_on() {
    kept(\"held\") == 4
}
end script
step travel 1 | Take a step.
step script held_on | Hold on.
";

/// What the check of a challenge measured.
#[derive(Debug, Clone, PartialEq)]
pub struct ChallengeReport {
    /// What the player was told as time ran out.
    pub failed: String,
    /// What they were told at the finish.
    pub finished: String,
}

/// Where the one marker stands, or an error when there is none or there
/// are several.
fn marker(session: &Session) -> Result<DVec3, String> {
    let world = session.simulation.server().ok_or("no server")?.world();
    let stand: Vec<DVec3> = world
        .iter::<Appearance>()
        .filter(|(_, look)| {
            matches!(look, Appearance::Primitive { shape: PrimitiveShape::Sphere, size, .. }
                if size.y > 30.0)
        })
        .filter_map(|(entity, _)| world.get::<Transform>(entity))
        .map(|transform| transform.translation)
        .collect();
    match stand[..] {
        [only] => Ok(only),
        _ => Err(format!(
            "{} markers stand and there should be one",
            stand.len()
        )),
    }
}

/// Walks up to the scenario's bicycle and gets on.
fn get_on(session: &mut Session, what: &str) -> Result<(), String> {
    walk_to(session, what, BICYCLE_AT_M, 1.5, 90.0)?;
    session.run("standing by the bicycle", 0.3)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("bicycle"), || {
        format!("{what}: no bicycle is offered: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the bicycle", 3.0, |m| {
        m.activity == PlayerActivity::Riding
    })?;
    Ok(())
}

/// Plays the challenge on `physics` and reports how it went, or says what
/// went wrong.
pub fn check_challenge(physics: Box<dyn PhysicsPort>) -> Result<ChallengeReport, String> {
    let coast = Coast::new()?;
    let degrees = |(east_m, north_m): (f64, f64)| {
        let at = coast.place(east_m, north_m);
        format!(
            "{} {}",
            at.latitude_rad.to_degrees(),
            at.longitude_rad.to_degrees()
        )
    };
    let text = format!(
        "scenario dash\ntitle Dash\nlimit 25\nmedal gold 1\nmedal silver 24\n\
         place bicycle {} 0\nplace boat {} 0\nstep reach {} 4 | Go to the start.\n\
         step enter | Get on the bicycle.\n\
         step reach {} 5 | Ride north.\n",
        degrees(BICYCLE_AT_M),
        // High and dry: the scenario must go on without it.
        degrees((0.0, 30.0)),
        degrees(BICYCLE_AT_M),
        degrees(FINISH_AT_M)
    );
    let scenario = Scenario::parse(&text).map_err(|error| error.to_string())?;
    let mut session = Session::start(physics, coast, |config| config.scenario = scenario)?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the marker being stood up", 0.6)?;
    let at_the_start = marker(&session)?;

    // The wrong way, and off.
    get_on(&mut session, "walking to the bicycle")?;
    session.run("the marker being moved", 0.6)?;
    let riding = session.status();
    expect(
        riding.scenario_text.contains("m north)") && riding.scenario_text.contains(" of 0:25"),
        || format!("the way and the clock are not told: {riding:?}"),
    )?;
    let moved_m = marker(&session)?.distance(at_the_start);
    expect((moved_m - 68.0).abs() < 2.0, || {
        format!("the marker for the finish stands {moved_m:.0} m from the start")
    })?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = std::f32::consts::FRAC_PI_2;
        input.right = 0.2;
    });
    session.run("riding the wrong way", 4.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.right = 0.0;
        input.jump = true;
    });
    session.until("braking", 10.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting off", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    let mut failed = String::new();
    for _ in 0..30 {
        session.run("time running out", 1.0)?;
        failed = session.status().scenario_text;
        if failed.starts_with("Out of time.") {
            break;
        }
    }
    expect(failed.starts_with("Out of time."), || {
        format!("the player is not told that time ran out: {failed:?}")
    })?;
    session.run("the marker being moved back", 0.6)?;
    let clock_s = session.status().attempt.map(|attempt| attempt.clock_s);
    expect(clock_s == Some(0.0), || {
        format!("the client is told a clock of {clock_s:?} s after the attempt failed")
    })?;
    let moved_m = marker(&session)?.distance(at_the_start);
    expect(moved_m < 0.1, || {
        format!("the marker stands {moved_m:.0} m from the start after the attempt failed")
    })?;

    // The bicycle is back where it began.
    get_on(&mut session, "walking to the bicycle again")?;
    session.set(|input| input.forward = 1.0);
    let mut finished = String::new();
    let mut from = session.before.unwrap_or_default();
    for _ in 0..120 {
        session.run("riding to the finish", 0.2)?;
        let (east, north) = session.before.unwrap_or_default();
        let track = (east - from.0).atan2(north - from.1);
        let wanted = (FINISH_AT_M.0 - east).atan2(FINISH_AT_M.1 - north);
        let off = wanted - track;
        // Steered by the way it is going, as a rider steers by eye.
        let right = off.sin().atan2(off.cos()).clamp(-0.6, 0.6) as f32;
        session.set(|input| input.right = right);
        from = (east, north);
        finished = session.status().scenario_text;
        if session.status().scenario_step.0 == 0 {
            break;
        }
    }
    expect(finished.starts_with("Silver!"), || {
        format!("the second attempt earned nothing: {finished:?}")
    })?;
    let finish = session
        .status()
        .attempt
        .and_then(|attempt| attempt.finish.map(|finish| (attempt.clock_s, finish)));
    let (clock_s, finish) = finish.ok_or("the client is not told how the attempt went")?;
    expect(
        clock_s == finish.seconds && finish.medal == Some(Medal::Silver) && clock_s > 1.0,
        || format!("the client is told of another attempt: {clock_s} s, {finish:?}"),
    )?;
    session.set(|input| input.forward = 0.0);
    session.run("the result being shown", 11.0)?;
    expect(session.status().scenario_step == (1, 3), || {
        format!(
            "the challenge cannot be tried again: {:?}",
            session.status()
        )
    })?;
    Ok(ChallengeReport { failed, finished })
}

/// Plays [`KEEPER_RUN`], whose script must remember across calls, fail one
/// attempt and pass the next.
pub fn check_keeper(script: Box<dyn ScriptPort>) -> Result<(), String> {
    let scenario = Scenario::parse(KEEPER_RUN).map_err(|error| error.to_string())?;
    let mut ports = ServerPorts::null();
    ports.script = script;
    let mut session = Session::start_on(ports, Coast::new()?, |config| {
        config.scenario = scenario;
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.set(|input| input.forward = 0.4);
    let mut failures = 0;
    let mut was = 0;
    for _ in 0..40 {
        session.run("holding on", 0.5)?;
        let status = session.status();
        failures += u32::from(was != 1 && status.scenario_text.starts_with("You let go."));
        was = u32::from(status.scenario_text.starts_with("You let go."));
        if status.scenario_step.0 == 0 {
            return expect(failures == 1, || {
                format!("the script failed {failures} attempts and should have failed one")
            });
        }
    }
    Err(format!(
        "the script never let the player finish: {:?}",
        session.status()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_challenge_is_failed_put_back_and_won() {
        check_challenge(Box::new(NullPhysics::new())).unwrap();
    }
}
