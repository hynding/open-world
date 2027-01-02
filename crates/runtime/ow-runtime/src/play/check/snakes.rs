//! The headless check of rattlesnakes.
//!
//! One lies out in the made-up hills in warm air. It rattles at a player who walks
//! up, bites one who stays right beside it, without killing, and crawls off. A player
//! who steps back is let be. With the rule off there are none.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::SnakeWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_wildlife::SnakeMood;

/// The longest a player may walk to it, in seconds, and how often it is looked how
/// things stand.
const WALKS_WITHIN_S: f64 = 90.0;
const LOOKS_EVERY_S: f64 = 0.1;
/// How near a careful player goes and how far they step back, in metres.
const CAREFUL_M: f64 = 4.0;
const STEPS_BACK_S: f64 = 4.0;

/// What the check of rattlesnakes measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnakeReport {
    /// How far off it began to rattle, in metres.
    pub warned_at_m: f64,
    /// The health left after the bite, 0 to 1.
    pub health_left: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn in_the_hills(physics: Box<dyn PhysicsPort>, share: f64) -> Result<Session, String> {
    let coast = Coast::new()?;
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("snakes.hill_share", share),
            ("snakes.goes_after_s", 60.0),
            ("time.fixed_hour", 13.0),
            ("wildlife.density", 0.0),
            ("traffic.density", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("looking about", 3.0)?;
    Ok(session)
}

/// Walks towards the nearest snake until `done`, or says why that cannot be. Returns
/// how far off the snake then is, in metres.
fn walk_up(session: &mut Session, done: impl Fn(&SnakeWatch, f64) -> bool) -> Result<f64, String> {
    let mut walked_s = 0.0;
    loop {
        let here = session.run("walking up to it", LOOKS_EVERY_S)?;
        walked_s += LOOKS_EVERY_S;
        let watch: SnakeWatch = resource(session);
        let nearest = watch
            .snakes
            .iter()
            .map(|(place, _)| session.frame.to_local(place.to_ecef()))
            .map(|at| (at.x - here.east_m, -at.z - here.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
            .ok_or_else(|| format!("no snake lies in the hills: {watch:?}"))?;
        let away_m = nearest.0.hypot(nearest.1);
        if done(&watch, away_m) {
            session.set(|input| input.forward = 0.0);
            return Ok(away_m);
        }
        expect(walked_s < WALKS_WITHIN_S, || {
            format!("the player is still {away_m:.1} m from it: {watch:?}")
        })?;
        session.set(|input| {
            input.heading_rad = nearest.0.atan2(nearest.1) as f32;
            input.forward = if away_m > 0.4 { 1.0 } else { 0.0 };
        });
    }
}

/// Meets rattlesnakes on `physics` and reports how that went, or says what went
/// wrong.
pub fn check_snakes(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SnakeReport, String> {
    let session = in_the_hills(physics(), 0.0)?;
    let none: SnakeWatch = resource(&session);
    expect(none.snakes.is_empty(), || {
        format!("snakes lie where none are to: {none:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = in_the_hills(physics(), 1.0)?;
    let warned_at_m = walk_up(&mut session, |watch, _| watch.warnings > 0)?;
    walk_up(&mut session, |_, away_m| away_m < CAREFUL_M)?;
    let health = session.run("standing still", 0.5)?.health;
    expect(health > 0.99, || format!("a warning hurt: {health}"))?;
    // Straight back the way they came.
    session.set(|input| {
        input.heading_rad += std::f32::consts::PI;
        input.forward = 1.0;
    });
    session.run("stepping back", STEPS_BACK_S)?;
    session.set(|input| input.forward = 0.0);
    session.run("leaving it be", 5.0)?;
    let watch: SnakeWatch = resource(&session);
    let is_calm = watch
        .snakes
        .iter()
        .all(|(_, mood)| *mood == SnakeMood::Lying);
    expect(watch.bites == 0 && is_calm, || {
        format!("it should lie still again: {watch:?}")
    })?;
    // And now someone who will not be told.
    walk_up(&mut session, |watch, _| watch.bites > 0)?;
    let bitten = session.run("having been bitten", 0.5)?;
    expect((0.05..0.95).contains(&bitten.health), || {
        format!("a bite hurts and does not kill: {bitten:?}")
    })?;
    session.run("it crawling off", 14.0)?;
    let watch: SnakeWatch = resource(&session);
    let is_gone = watch
        .snakes
        .iter()
        .all(|(_, mood)| *mood != SnakeMood::Going);
    expect(is_gone && watch.bites == 1, || {
        format!("it should bite once and be gone: {watch:?}")
    })?;
    frames += session.frames;
    Ok(SnakeReport {
        warned_at_m,
        health_left: bitten.health,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_rattlesnake_warns_first_and_bites_who_stays() {
        let report = check_snakes(|| Box::new(NullPhysics::new())).unwrap();
        assert!(
            (2.0..5.5).contains(&report.warned_at_m),
            "warned at {} m",
            report.warned_at_m
        );
    }
}
