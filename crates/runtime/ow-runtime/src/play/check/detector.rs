//! The headless check of a metal detector.
//!
//! The player walks up a beach with one until it beeps, goes where it says and digs there
//! with a spade until the thing comes to light. Then it is gone. Somebody without a
//! detector is told nothing.

use super::dig::hold_the_spade;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{DetectorWatch, DigWatch, NoiseWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// How far along the beach the player looks, in metres, and how far down it from the start.
const LOOKS_M: f64 = 60.0;
const BEACH_NORTH_M: f64 = -40.0;
/// How far in front of the feet a spade goes in, in metres.
const DIGS_AHEAD_M: f64 = 0.95;
/// How much nearer or farther the thing may be for a dig, in metres, and how often the
/// player goes up to it for that.
const CLOSE_ENOUGH_M: f64 = 0.6;
const MOST_TRIES: u32 = 8;
/// How many spadefuls the thing may take.
const MOST_SPADEFULS: u32 = 8;

/// What the check of a metal detector measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetectorReport {
    /// How often it beeped until the thing was dug up.
    pub beeps: u32,
    /// How many spadefuls that took.
    pub spadefuls: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session at the start with some things in the bag.
fn start(physics: Box<dyn PhysicsPort>, carries: &[&str]) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = carries.iter().map(|item| ((*item).to_owned(), 1)).collect();
        for (rule, value) in [
            ("buried.sand_share", 1.0),
            ("buried.earth_share", 1.0),
            ("dig.find_share", 0.0),
            ("economy.starter_gear", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// Walks along the beach until something is told of, and returns where that lies.
fn look_for_something(session: &mut Session) -> Result<Option<Geodetic>, String> {
    let mut north_m = 0.0;
    let mut east_m = 0.0;
    while east_m < LOOKS_M {
        (east_m, north_m) = if north_m > BEACH_NORTH_M {
            (east_m, north_m - 3.0)
        } else {
            (east_m + 3.0, north_m)
        };
        walk_to(
            session,
            "looking for something",
            (east_m, north_m),
            0.6,
            20.0,
        )?;
        if let Some(at) = resource::<DetectorWatch>(session).tells_of {
            return Ok(Some(at));
        }
    }
    Ok(None)
}

/// Finds something with a detector on what `physics` makes and reports how it went, or
/// says what went wrong.
pub fn check_detector(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<DetectorReport, String> {
    let mut session = start(physics(), &["spade"])?;
    walk_to(&mut session, "walking without one", (0.0, -12.0), 0.6, 30.0)?;
    let told = resource::<DetectorWatch>(&session);
    expect(told == DetectorWatch::default(), || {
        format!("somebody without a detector is told of something: {told:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = start(physics(), &["spade", "metal-detector"])?;
    hold_the_spade(&mut session)?;
    let lies = look_for_something(&mut session)?.ok_or("the detector tells of nothing")?;
    session.set(|input| (input.right, input.forward) = (0.0, 0.0));
    session.run("listening", 0.5)?;
    let told = session.status().prompt;
    expect(told.contains("The detector"), || {
        format!("the player is not told which way it is: {told:?}")
    })?;
    // Up to it, so that the spade goes in where it lies. A runner takes a step to stop.
    let to = session.frame.to_local(lies.to_ecef());
    let mut far_m = f64::INFINITY;
    for _ in 0..MOST_TRIES {
        let at = session.run("standing", 0.5)?;
        let out = (to.x - at.east_m, -to.z - at.north_m);
        far_m = out.0.hypot(out.1);
        if (far_m - DIGS_AHEAD_M).abs() < CLOSE_ENOUGH_M {
            session.set(|input| input.heading_rad = out.0.atan2(out.1) as f32);
            session.run("turning to it", 0.5)?;
            break;
        }
        let short = 1.0 - DIGS_AHEAD_M / far_m.max(0.1);
        let stands_m = (at.east_m + out.0 * short, at.north_m + out.1 * short);
        walk_to(&mut session, "going up to it", stands_m, 0.3, 20.0)?;
        session.set(|input| (input.right, input.forward) = (0.0, 0.0));
    }
    expect((far_m - DIGS_AHEAD_M).abs() < CLOSE_ENOUGH_M, || {
        format!("the player stands {far_m:.2} m from it")
    })?;
    let had_cents = session.status().money_cents;
    let mut spadefuls = 0;
    while resource::<DetectorWatch>(&session).dug_up == 0 {
        expect(spadefuls < MOST_SPADEFULS, || {
            let dug: DigWatch = resource(&session);
            let off_m = dug
                .holes
                .iter()
                .map(|(at, _)| at.to_ecef().distance(lies.to_ecef()));
            let off_m = off_m.fold(f64::INFINITY, f64::min);
            format!("nothing comes to light {off_m:.2} m away: {dug:?}")
        })?;
        session.set(|input| input.strike_presses += 1);
        session.run("digging", 1.0)?;
        spadefuls += 1;
    }
    let said = session.status().prompt;
    expect(
        said.contains("in the earth") && session.status().money_cents >= had_cents,
        || format!("the player is not told what it is: {said:?}"),
    )?;
    let still = resource::<DetectorWatch>(&session).tells_of;
    expect(still != Some(lies), || {
        "the detector still tells of what has been dug up".to_owned()
    })?;
    let beeps = resource::<NoiseWatch>(&session)
        .made
        .get(&NoiseKind::Beep)
        .copied()
        .unwrap_or(0);
    expect(beeps > 0, || "the detector does not beep".to_owned())?;
    frames += session.frames;
    Ok(DetectorReport {
        beeps,
        spadefuls,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_detector_finds_what_somebody_lost_on_the_null_engine() {
        let report = check_detector(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.beeps > 1, "{report:?}");
    }
}
