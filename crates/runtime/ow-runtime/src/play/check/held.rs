//! The headless check of an officer who holds a player fast.
//!
//! An officer comes up to a player who waits for them and takes hold of them. The player gets
//! nowhere while they are held, breaks free by jumping, and is sought again and stopped once
//! more, for that as well.

use super::strike::resource;
use super::{Coast, Moment, Session, expect};
use crate::play::server::{LawWatch, Seek};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long an officer may take to come, in seconds.
const COMES_WITHIN_S: f64 = 60.0;
/// The most jumps it may take to break free.
const MOST_JUMPS: u32 = 15;

/// What the check of the hold measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldReport {
    /// How far the player got while they were held, in metres.
    pub got_m: f64,
    /// How many jumps it took to break free.
    pub jumps: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Waits until an officer has taken hold of the player so many times.
fn held(session: &mut Session, times: u32) -> Result<Moment, String> {
    for _ in 0..(COMES_WITHIN_S * super::RATE_HZ) as u32 {
        let now = session.step()?;
        if let Some(now) = now
            && resource::<LawWatch>(session).held >= times
        {
            return Ok(now);
        }
    }
    let law = resource::<LawWatch>(session);
    Err(format!("nobody took hold of the player: {law:?}"))
}

/// Has an officer take hold of a player on `physics` and reports how it went, or says what
/// went wrong.
pub fn check_held(physics: Box<dyn PhysicsPort>) -> Result<HeldReport, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        for (rule, value) in [
            ("conflict.enabled", 0.0),
            ("traffic.density", 0.0),
            ("law.officer_from_m", 40.0),
            ("law.holds_s", 20.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    if let Some(server) = session.simulation.server_mut() {
        server.world_mut().insert_resource(Seek);
    }
    let first = held(&mut session, 1)?;
    session.run("being told", 0.2)?;
    let told = session.status().prompt;
    expect(told.contains("They hold you fast"), || {
        format!("not told of it: {told:?}")
    })?;
    session.set(|input| (input.forward, input.sprint) = (1.0, true));
    let still = session.run("pulling away", 1.5)?;
    let got_m = (still.east_m - first.east_m).hypot(still.north_m - first.north_m);
    expect(got_m < 0.6, || format!("they got {got_m:.1} m away"))?;
    let officers = resource::<LawWatch>(&session).officers;
    let apart_m = officers.first().map_or(f64::MAX, |at| {
        let at = session.frame.to_local(at.to_ecef());
        (at.x - still.east_m).hypot(-at.z - still.north_m)
    });
    expect((0.3..1.2).contains(&apart_m), || {
        format!("whoever holds them is {apart_m:.1} m off")
    })?;
    let mut jumps = 0;
    while resource::<LawWatch>(&session).broke_free == 0 {
        jumps += 1;
        expect(jumps <= MOST_JUMPS, || "they cannot break free".to_owned())?;
        session.set(|input| input.jump = true);
        session.run("jumping", 0.1)?;
        session.set(|input| input.jump = false);
        session.run("coming down", 0.1)?;
    }
    let law = resource::<LawWatch>(&session);
    expect(law.stopped == 1 && !law.officers.is_empty(), || {
        format!("nobody is after them: {law:?}")
    })?;
    let away = session.run("running", 1.0)?;
    let ran_m = (away.east_m - still.east_m).hypot(away.north_m - still.north_m);
    expect(ran_m > 2.0, || format!("they ran {ran_m:.1} m"))?;
    session.set(|input| (input.forward, input.sprint) = (0.0, false));
    held(&mut session, 2)?;
    let again = resource::<LawWatch>(&session);
    let paid = again.penalties_cents - law.penalties_cents;
    expect(paid > law.penalties_cents, || {
        format!("breaking free cost nothing: {again:?}")
    })?;
    Ok(HeldReport {
        got_m,
        jumps,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_officer_holds_a_player_fast_until_they_break_free() {
        let report = check_held(Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.jumps >= 8, "{report:?}");
    }
}
