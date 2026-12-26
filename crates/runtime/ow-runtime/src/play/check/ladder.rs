//! The headless check of ladders.
//!
//! A player walks out over the edge of a pier where its ladder is, climbs down to
//! the sea, swims back at it and climbs up again to stand on the deck. Half way
//! the jump control lets go of it.

use super::traversal::walk_to;
use super::{Coast, DECK_HALF_M, DECK_M, Moment, RATE_HZ, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnFoot, Swimming};
use ow_session::StandIn;
use std::f32::consts::PI;

/// How far north of the start the made-up pier has its middle, in metres: over
/// deep water.
const PIER_NORTH_M: f64 = -90.0;
/// How far from the edge the player walks to before the ladder, in metres.
const FROM_EDGE_M: f64 = 1.5;
/// How long a way up or down may take, in seconds.
const CLIMBS_WITHIN_S: f64 = 30.0;
/// How far from the deck's height someone stands on it, in metres.
const HEIGHT_SLACK_M: f64 = 0.3;
/// How far down someone is who lets go, in metres under the deck.
const LETS_GO_M: f64 = 5.0;

/// What the check of ladders measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LadderReport {
    /// How long going down to the water took, in seconds.
    pub down_s: f64,
    /// How long going up again took, in seconds.
    pub up_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn is_on_it(moment: &Moment) -> bool {
    moment.figure == Some(StandIn::OnLadder)
}

/// Walks a session's player from the middle of the deck out over its edge, until
/// they hang on the ladder.
fn takes_it(session: &mut Session) -> Result<(), String> {
    session.until("standing on the pier", 20.0, |m| m.activity == OnFoot)?;
    let edge = (0.0, PIER_NORTH_M - DECK_HALF_M + FROM_EDGE_M);
    walk_to(session, "walking to the ladder", edge, 0.3, 30.0)?;
    session.set(|input| {
        input.heading_rad = PI;
        input.forward = 1.0;
    });
    session.until("taking the ladder from its top", 6.0, is_on_it)?;
    Ok(())
}

/// Has a player use a ladder on `physics` and reports how it went, or says what
/// went wrong. Without solid decks nobody can stand at its top, and nothing is
/// looked at.
pub fn check_ladder(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LadderReport, String> {
    let mut report = LadderReport {
        down_s: 0.0,
        up_s: 0.0,
        frames: 0,
    };
    if !physics().capabilities().collisions {
        return Ok(report);
    }
    let start = || -> Result<Session, String> {
        let mut coast = Coast::new()?;
        coast.deck_north_m = Some(PIER_NORTH_M);
        let middle = coast.place(0.0, PIER_NORTH_M);
        Session::start(physics(), coast, |config| {
            config.start = middle;
            config.deck_m = Some(DECK_M);
        })
    };

    let mut session = start()?;
    takes_it(&mut session)?;
    let before = session.frames;
    session.until("climbing down to the sea", CLIMBS_WITHIN_S, |m| {
        m.activity == Swimming
    })?;
    report.down_s = f64::from(session.frames - before) / RATE_HZ;
    session.set(|input| input.heading_rad = 0.0);
    session.until("taking the ladder from the sea", 10.0, is_on_it)?;
    let before = session.frames;
    session.until("climbing up to the deck", CLIMBS_WITHIN_S, |m| {
        m.activity == OnFoot
    })?;
    report.up_s = f64::from(session.frames - before) / RATE_HZ;
    session.set(|input| input.forward = 0.0);
    let up = session.run("standing on the deck again", 1.0)?;
    expect((up.height_m - DECK_M).abs() < HEIGHT_SLACK_M, || {
        format!("not on the deck but at {:.2} m", up.height_m)
    })?;
    report.frames += session.frames;

    let mut session = start()?;
    takes_it(&mut session)?;
    session.until("climbing half way", CLIMBS_WITHIN_S, |m| {
        m.height_m < DECK_M - LETS_GO_M
    })?;
    session.set(|input| {
        input.forward = 0.0;
    });
    let held = session.run("holding on", 1.0)?;
    let still = session.run("holding on longer", 1.0)?;
    expect(
        is_on_it(&still) && (still.height_m - held.height_m).abs() < 0.05,
        || format!("does not hold on: {held:?}, then {still:?}"),
    )?;
    session.set(|input| input.jump = true);
    session.until("letting go", 2.0, |m| !is_on_it(m))?;
    session.set(|input| input.jump = false);
    session.until("falling into the sea", 6.0, |m| m.activity == Swimming)?;
    report.frames += session.frames;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ladders_are_climbed_on_the_null_engine() {
        let report = check_ladder(|| Box::new(ow_null::NullPhysics::new()));
        assert_eq!(report.map(|report| report.frames), Ok(0));
    }
}
