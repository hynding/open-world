//! The headless check of sandcastles.
//!
//! The player walks down to the beach with a bucket and spade and builds a castle to its
//! flag, and is told that it is finished. They walk over it, and it is a heap. The sea takes
//! the next. With the rule off a bucket is only carried.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{Flood, SandcastleWatch};
use ow_destruction::CASTLE_PARTS;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the castles are built, in metres east and north of the start, and how far the sea
/// comes up, in metres.
const BEACH_M: (f64, f64) = (0.0, -60.0);
const SEA_UP_M: f64 = 3.0;
/// How far the player walks over the first, in metres.
const OVER_IT_M: f64 = 3.0;

/// What the check of sandcastles measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SandcastleReport {
    /// What came of the castles.
    pub castles: SandcastleWatch,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session in which the player stands on the beach with a bucket in the hand, and looks
/// along the shore.
fn start(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = vec![("sand-bucket".to_owned(), 1)];
        for (rule, value) in [
            ("sandcastle.enabled", enabled),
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
    walk_to(&mut session, "walking down the beach", BEACH_M, 1.5, 60.0)?;
    session.set(|input| {
        (input.right, input.forward) = (0.0, 0.0);
        input.heading_rad = std::f32::consts::FRAC_PI_2;
    });
    session.run("standing on the beach", 1.0)?;
    Ok(session)
}

/// Turns out so many bucketfuls and returns what has come of the castles.
fn build(session: &mut Session, buckets: usize) -> Result<SandcastleWatch, String> {
    for _ in 0..buckets {
        session.set(|input| input.strike_presses += 1);
        session.run("building a sandcastle", 1.2)?;
    }
    Ok(resource(session))
}

/// Builds on what `physics` makes and reports how it went, or says what went wrong.
pub fn check_sandcastle(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<SandcastleReport, String> {
    let mut session = start(physics(), 0.0)?;
    let watch = build(&mut session, 2)?;
    expect(watch == SandcastleWatch::default(), || {
        format!("a castle stands though none should: {watch:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = start(physics(), 1.0)?;
    let begun = build(&mut session, 3)?;
    expect(
        (begun.standing, begun.parts, begun.finished) == (1, 3, 0),
        || format!("three bucketfuls are not one castle: {begun:?}"),
    )?;
    // One press more than there are parts.
    let whole = build(&mut session, CASTLE_PARTS - 2)?;
    expect(
        (whole.standing, whole.parts, whole.finished) == (1, CASTLE_PARTS, 1),
        || format!("the castle is not finished: {whole:?}"),
    )?;
    session.set(|input| input.forward = 1.0);
    let from = session.run("setting off", 0.1)?;
    session.until("walking over the castle", 8.0, |m| {
        m.distance_m(&from) >= OVER_IT_M
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("looking back", 1.0)?;
    let trodden: SandcastleWatch = resource(&session);
    expect((trodden.standing, trodden.levelled) == (0, 1), || {
        format!("the player walks through a castle: {trodden:?}")
    })?;
    expect(count(&session, StandIn::Heap) == 1, || {
        "nothing is left of the castle to be seen".to_owned()
    })?;

    let next = build(&mut session, 2)?;
    expect(next.standing == 1, || {
        format!("nobody can build a second castle: {next:?}")
    })?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Flood { metres: SEA_UP_M });
    let mut castles = next;
    for _ in 0..40 {
        session.run("the sea coming up", 1.0)?;
        castles = resource(&session);
        if castles.standing == 0 {
            break;
        }
    }
    expect((castles.standing, castles.washed_away) == (0, 1), || {
        format!("the sea leaves a castle that it reaches: {castles:?}")
    })?;
    frames += session.frames;
    Ok(SandcastleReport { castles, frames })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_castle_is_built_trodden_down_and_taken_by_the_sea() {
        let report = check_sandcastle(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.castles.finished, 1, "{report:?}");
    }
}
