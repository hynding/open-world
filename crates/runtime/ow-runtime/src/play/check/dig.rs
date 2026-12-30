//! The headless check of digging.
//!
//! The player takes a spade in the hand and digs: the hole and the heap beside it grow
//! with every spadeful until the sides fall in, and what others lost turns up. A second
//! hole, on the beach, is filled when the sea comes up, and the first is still there.
//! With the rule off a spade digs nothing.

use super::medics::count;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{DigWatch, Flood};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// How much a hole takes in this check and how much a spadeful is, in litres.
const MOST_L: f64 = 60.0;
const SPADEFUL_L: f64 = 12.0;
/// Where the second hole is dug, on the beach, in metres east and north of the start,
/// and how far the sea comes up, in metres.
const BEACH_M: (f64, f64) = (0.0, -60.0);
const SEA_UP_M: f64 = 3.0;

/// What the check of digging measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DigReport {
    /// How far across the first hole was when it got no deeper, in metres.
    pub across_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has the player take their spade in the hand.
pub(super) fn hold_the_spade(session: &mut Session) -> Result<(), String> {
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.2)?;
    // What is carried at the start may be in the hand already.
    let bag = session.status();
    if !bag
        .panel
        .iter()
        .any(|line| line.contains("Spade (in hand)"))
    {
        choose(session, choice_for(&bag, "Spade")?)?;
    }
    session.set(|input| input.bag_presses += 1);
    session.run("closing the bag", 0.2)?;
    Ok(())
}

/// A session in which the player stands there with a spade in the hand.
fn start(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = vec![("spade".to_owned(), 1)];
        for (rule, value) in [
            ("dig.enabled", enabled),
            ("dig.most_l", MOST_L),
            ("dig.spadeful_l", SPADEFUL_L),
            ("dig.find_share", 1.0),
            ("surge.rise_seconds", 10.0),
            ("economy.starter_gear", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    hold_the_spade(&mut session)?;
    Ok(session)
}

/// Digs as fast as the spade goes, so many times, and returns what has been dug.
fn dig(session: &mut Session, times: u32) -> Result<DigWatch, String> {
    for _ in 0..times {
        session.set(|input| input.strike_presses += 1);
        session.run("digging", 1.0)?;
    }
    Ok(resource(session))
}

/// Digs on what `physics` makes and reports how it went, or says what went wrong.
pub fn check_dig(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DigReport, String> {
    let mut session = start(physics(), 0.0)?;
    let watch = dig(&mut session, 2)?;
    expect(watch == DigWatch::default(), || {
        format!("a spade digs though it should not: {watch:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = start(physics(), 1.0)?;
    let had_cents = session.status().money_cents;
    let small = dig(&mut session, 1)?;
    let more = (MOST_L / SPADEFUL_L) as u32;
    let large = dig(&mut session, more)?;
    let across = |watch: &DigWatch| match watch.holes.as_slice() {
        [(_, across_m)] => Ok(*across_m),
        holes => Err(format!("there are {} holes, not one", holes.len())),
    };
    let (small_m, across_m) = (across(&small)?, across(&large)?);
    // The last spadeful finds the hole as deep as it gets.
    expect(large.spadefuls == more && across_m > small_m * 1.5, || {
        format!("the hole does not grow as it is dug: {small:?}, {large:?}")
    })?;
    expect(
        count(&session, StandIn::Hole) == 1 && count(&session, StandIn::Heap) == 1,
        || "the hole or its heap is not there to be seen".to_owned(),
    )?;
    expect(
        large.found == more && session.status().money_cents > had_cents,
        || format!("nothing turns up: {large:?}"),
    )?;

    walk_to(&mut session, "walking down the beach", BEACH_M, 1.5, 60.0)?;
    session.set(|input| (input.right, input.forward) = (0.0, 0.0));
    session.run("standing on the beach", 1.0)?;
    let two = dig(&mut session, 2)?;
    expect(two.holes.len() == 2, || {
        format!("nobody can dig on the beach: {two:?}")
    })?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Flood { metres: SEA_UP_M });
    let mut left = two;
    for _ in 0..40 {
        session.run("the sea coming up", 1.0)?;
        left = resource(&session);
        if left.holes.len() < 2 {
            break;
        }
    }
    expect(left.holes == large.holes, || {
        format!("the sea does not fill the one it reaches: {left:?}")
    })?;
    frames += session.frames;
    Ok(DigReport { across_m, frames })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn holes_are_dug_and_the_sea_fills_them() {
        let report = check_dig(|| Box::new(NullPhysics::new())).unwrap();
        assert!((0.5..0.8).contains(&report.across_m), "{report:?}");
    }
}
