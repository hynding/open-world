//! The headless check of sitting down on a bench.
//!
//! The player runs until they are out of breath, sits down on a bench by the
//! made-up street, gets their breath and some health back sooner than
//! standing, and gets up again on the side the bench faces. By day one of the
//! townspeople sits down there, and goes on their way.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::BenchWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long the player sits, in seconds.
const SITS_S: f64 = 10.0;

/// Where the bench stands, in metres east and north of the start: on the
/// near side of the street.
const BENCH_AT_M: (f64, f64) = (-14.0, 8.0);

/// The longest it may take until one of the townspeople sits down, and until
/// the bench is empty again, in seconds.
const TOWN_SECONDS: u32 = 900;

/// What the check of sitting down measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BenchReport {
    /// The share of their stamina the player had when they sat down.
    pub winded: f64,
    /// The share they had when they got up.
    pub rested: f64,
    /// How long the first of the townspeople sat, in seconds.
    pub neighbour_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Waits by day until one of the townspeople has sat down and got up again.
/// Returns how long they sat, in seconds, and how many frames it took.
fn watch_the_bench(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut coast = Coast::with_town()?;
    coast.bench_at_m = Some(BENCH_AT_M);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("time.fixed_hour", 12.0);
    })?;
    let mut waits_until = |wanted: bool| -> Result<f64, String> {
        for second in 0..TOWN_SECONDS {
            session.run("the townspeople going by", 1.0)?;
            if (resource::<BenchWatch>(&session).townspeople > 0) == wanted {
                return Ok(f64::from(second + 1));
            }
        }
        Err(format!("a bench with someone on it: never {wanted}"))
    };
    waits_until(true)?;
    let sat_s = waits_until(false)?;
    Ok((sat_s, session.frames))
}

/// Sits down with the adapter `physics` makes and reports what good it did, or says what went
/// wrong.
pub fn check_bench(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BenchReport, String> {
    use PlayerActivity::OnFoot;
    let mut coast = Coast::with_town()?;
    coast.bench_at_m = Some(BENCH_AT_M);
    let mut session = Session::start(physics(), coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            // Nobody about to be talked to instead.
            ("time.fixed_hour", 3.5),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the street being set out", 1.0)?;
    let benches = resource::<BenchWatch>(&session).benches;
    let found = benches
        .iter()
        .map(|(place, heading_rad)| {
            let local = session.frame.to_local(place.to_ecef());
            (local.x, -local.z, *heading_rad)
        })
        .min_by(|a, b| {
            let far = |at: &(f64, f64, f64)| (at.0 - stood.east_m).hypot(at.1 - stood.north_m);
            far(a).total_cmp(&far(b))
        });
    let (east_m, north_m, heading_rad) =
        found.ok_or("there is no bench along the street".to_owned())?;
    let ahead_m = 1.3;
    let before = (
        east_m + heading_rad.sin() * ahead_m,
        north_m + heading_rad.cos() * ahead_m,
    );
    // Past it at a run, and back at a walk.
    walk_to(&mut session, "running to the bench", before, 0.4, 60.0)?;
    let mut at = session.run("stopping", 0.3)?;
    for _ in 0..(10.0 * super::RATE_HZ) as u32 {
        let (east, north) = (before.0 - at.east_m, before.1 - at.north_m);
        if east.hypot(north) < 0.3 {
            break;
        }
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = 0.5;
        });
        if let Some(moment) = session.step()? {
            at = moment;
        }
    }
    session.set(|input| input.forward = 0.0);
    session.run("standing by it", 0.2)?;
    let offered = session.status();
    expect(offered.prompt == "Press E to sit down", || {
        format!("nobody may sit down at the bench: {offered:?}")
    })?;
    let winded = f64::from(offered.stamina);
    session.set(|input| input.use_presses += 1);
    let sat = session.run("sitting", SITS_S)?;
    let rested = f64::from(session.status().stamina);
    expect(
        resource::<BenchWatch>(&session).sitting == 1
            && (sat.east_m - east_m).hypot(sat.north_m - north_m) < 0.6,
        || format!("the player does not sit: {sat:?} by {east_m:.1}, {north_m:.1}"),
    )?;
    expect(rested > winded, || {
        format!("sitting did no good: {winded:.2} to {rested:.2}")
    })?;
    session.set(|input| input.forward = 1.0);
    session.run("getting up", 0.2)?;
    session.set(|input| input.forward = 0.0);
    let up = session.run("standing", 0.5)?;
    let ahead_m =
        (up.east_m - east_m) * heading_rad.sin() + (up.north_m - north_m) * heading_rad.cos();
    expect(
        resource::<BenchWatch>(&session).sitting == 0 && ahead_m > 0.4,
        || format!("the player did not get up: {up:?}"),
    )?;
    let frames = session.frames;
    drop(session);
    let (neighbour_s, watched) = watch_the_bench(physics())?;
    Ok(BenchReport {
        winded,
        rested,
        neighbour_s,
        frames: frames + watched,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn someone_sits_down_gets_their_breath_back_and_gets_up() {
        let report = check_bench(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.rested > report.winded, "{report:?}");
    }
}
