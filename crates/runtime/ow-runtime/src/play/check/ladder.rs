//! The headless check of ladders.
//!
//! A player walks out over the edge of a pier where its ladder is, climbs down to
//! the sea, swims back at it and climbs up again to stand on the deck. Half way
//! the jump control lets go of it. Another jumps at a palm and climbs it, which nobody does who
//! only walks at it.

use super::traversal::walk_to;
use super::{Coast, DECK_HALF_M, DECK_M, Moment, PALM_M, RATE_HZ, Session, expect};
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

/// Where the palm stands from the start, east and north in metres.
const PALM_AT_M: (f64, f64) = (0.0, 8.0);
/// How near its middle somebody jumps at it, in metres.
const TAKES_FROM_M: f64 = 0.9;
/// What share of its height somebody who climbs it gets up, the least and the most.
const PALM_SHARES: (f64, f64) = (0.7, 0.95);

/// What the check of ladders measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LadderReport {
    /// How long going down to the water took, in seconds.
    pub down_s: f64,
    /// How long going up again took, in seconds.
    pub up_s: f64,
    /// How far up the palm they got, in metres.
    pub palm_m: f64,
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
        palm_m: 0.0,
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

    let (palm_m, frames) = up_a_palm(physics())?;
    report.palm_m = palm_m;
    report.frames += frames;
    Ok(report)
}

/// Has a player walk at a palm, and then jump at it, climb it and come down again. Returns how
/// far up they got, in metres, and how many frames it took.
fn up_a_palm(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut coast = Coast::new()?;
    coast.palm_m = Some(PALM_AT_M);
    let mut session = Session::start(physics, coast, |_| {})?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let at_it = session.until("walking at the palm", 6.0, |m| {
        m.north_m > PALM_AT_M.1 - TAKES_FROM_M
    })?;
    expect(!is_on_it(&at_it), || {
        format!("whoever only walks at a palm should not climb it: {at_it:?}")
    })?;
    session.set(|input| input.jump = true);
    session.until("taking hold of the palm", 2.0, is_on_it)?;
    session.set(|input| input.jump = false);
    let up = session.run("climbing the palm", CLIMBS_WITHIN_S)?;
    let up_m = up.height_m - stood.height_m;
    expect(
        is_on_it(&up) && (PALM_SHARES.0..PALM_SHARES.1).contains(&(up_m / f64::from(PALM_M))),
        || format!("not up in the palm but {up_m:.1} m up: {up:?}"),
    )?;
    session.set(|input| input.forward = -1.0);
    session.until("climbing down the palm", CLIMBS_WITHIN_S, |m| {
        m.activity == OnFoot && !is_on_it(m)
    })?;
    session.set(|input| input.forward = 0.0);
    let down = session.run("standing by the palm", 1.0)?;
    expect(down.health > 0.99, || format!("hurt by climbing: {down:?}"))?;
    Ok((up_m, session.frames))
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
