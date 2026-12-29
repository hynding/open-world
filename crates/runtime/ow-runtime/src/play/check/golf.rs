//! A player tees off, walks after their ball and holes it.

use super::{Coast, Session, expect};
use crate::play::GolfWatch;
use ow_built::PavedKind;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the middle of the tee and of the green is, in metres east and north of the start, and
/// how long and wide each is, in metres.
const TEE_M: ((f64, f64), (f64, f64)) = ((-14.0, -6.0), (5.0, 5.0));
const GREEN_M: ((f64, f64), (f64, f64)) = ((6.0, 95.0), (22.0, 18.0));
/// How near their ball the player goes, in metres.
const STANDS_WITHIN_M: f64 = 1.2;
/// How long they have for the hole, in seconds.
const PLAYS_FOR_S: f64 = 240.0;
/// How long the others have for it after that, in seconds.
const OTHERS_TAKE_S: u32 = 300;

/// What the check of the golf course measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GolfReport {
    /// How many strokes the player needed.
    pub strokes: u32,
    /// How many strokes the two others who play there had made by the end.
    pub others: u32,
    /// How many frames the session took.
    pub frames: u32,
}

fn watch(session: &Session) -> GolfWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<GolfWatch>())
        .copied()
        .unwrap_or_default()
}

/// Where a place in Earth-centred metres is, in metres east and north of the start.
fn around(session: &Session, at: Option<DVec3>) -> Option<(f64, f64)> {
    let at = Geodetic::from_ecef(at?);
    session.around(&[at]).first().copied()
}

fn starts(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.grounds.push((PavedKind::Tee, TEE_M.0, TEE_M.1));
    coast.grounds.push((PavedKind::Green, GREEN_M.0, GREEN_M.1));
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("golf.enabled", enabled);
        let _ = config.rules.set("golf.in_use_share", 1.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    super::traversal::walk_to(&mut session, "walking to the tee", TEE_M.0, 1.0, 30.0)?;
    session.run("standing on the tee", 0.5)?;
    Ok(session)
}

/// Plays a hole on the adapter given and reports how it went, or says what went wrong.
pub fn check_golf(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<GolfReport, String> {
    let session = starts(physics(), 0.0)?;
    let prompt = session.status().prompt;
    expect(!prompt.contains("tee off"), || {
        format!("golf is offered though the rules say no: {prompt:?}")
    })?;
    let mut session = starts(physics(), 1.0)?;
    let playing = watch(&session).parties;
    expect(playing == 1, || {
        format!("{playing} parties of others play the only hole")
    })?;
    let prompt = session.status().prompt;
    expect(prompt.contains("tee off"), || {
        format!("nothing is offered on the tee: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("teeing off", 0.3)?;
    let prompt = session.status().prompt;
    expect(prompt.starts_with("Par 3, stroke 1."), || {
        format!("the player is not told how to play: {prompt:?}")
    })?;
    // Walks to the ball wherever it lies, looks at the flag, swings and strikes in time.
    let mut swings = false;
    for _ in 0..(PLAYS_FOR_S * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let seen = watch(&session);
        if seen.holed > 0 {
            break;
        }
        let (Some(ball), Some(pin)) = (around(&session, seen.ball), around(&session, seen.pin))
        else {
            return Err(format!("the player does not play any more: {seen:?}"));
        };
        let (east, north) = (ball.0 - at.east_m, ball.1 - at.north_m);
        let goes = seen.lies && east.hypot(north) > STANDS_WITHIN_M;
        let heading = if goes {
            east.atan2(north)
        } else {
            (pin.0 - ball.0).atan2(pin.1 - ball.1)
        };
        let begins = seen.lies && !goes && !swings && at.speed_m_s < 0.1;
        let strikes = swings && seen.power >= seen.wants;
        if begins || strikes {
            swings = begins;
        }
        session.set(|input| {
            input.forward = if goes { 1.0 } else { 0.0 };
            input.sprint = east.hypot(north) > 6.0;
            input.heading_rad = heading as f32;
            input.push_presses += u32::from(begins || strikes);
        });
    }
    session.run("leaving the green", 0.2)?;
    let seen = watch(&session);
    expect(seen.holed == 1 && seen.playing == 0, || {
        format!("the ball did not get into the hole: {seen:?}")
    })?;
    // The others walk after their balls and hole them too.
    let mut others = seen;
    for _ in 0..OTHERS_TAKE_S {
        if others.others_holed >= 2 {
            break;
        }
        session.run("watching the others", 1.0)?;
        others = watch(&session);
    }
    expect(others.others_holed >= 2, || {
        format!("the others did not finish the hole: {others:?}")
    })?;
    Ok(GolfReport {
        strokes: seen.strokes,
        others: others.others,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_plays_a_hole_of_golf() {
        let report = check_golf(|| Box::new(NullPhysics::new())).unwrap();
        assert!((1..=8).contains(&report.strokes), "{report:?}");
    }
}
