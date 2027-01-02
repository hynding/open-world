//! The headless check of skunks.
//!
//! By night a skunk is about in the made-up town. A player who walks right up to it is
//! sprayed, once, and told so; they smell of it for a while and then no longer. With the
//! spraying switched off nothing happens to them.

use super::sound::heard_in;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{SkunkWatch, WildlifeWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;
use ow_sound::NoiseKind;
use ow_wildlife::Species;

/// The longest a player may walk to it, in seconds, and how often it is looked where it is.
const WALKS_WITHIN_S: f64 = 120.0;
const LOOKS_EVERY_S: f64 = 0.1;
/// How near the player goes, in metres, and how long the smell stays in this check, in
/// seconds.
const TOUCHES_M: f64 = 1.2;
const SMELLS_S: f64 = 12.0;

/// What the check of skunks measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkunkReport {
    /// How far off the player was when it sprayed, in metres.
    pub sprayed_at_m: f64,
    /// How long they smelt of it, in seconds.
    pub smelt_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn by_night(physics: Box<dyn PhysicsPort>, sprays_within_m: f64) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_many_houses()?, |config| {
        for (rule, value) in [
            ("skunk.sprays_within_m", sprays_within_m),
            ("skunk.smells_s", SMELLS_S),
            ("wildlife.skunk_share", 1.0),
            ("wildlife.density", 50.0),
            ("time.fixed_hour", 0.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the animals being put out", 2.0)?;
    Ok(session)
}

/// Walks up to the nearest skunk until one sprays or it cannot be nearer. Returns how far
/// off it then is, in metres.
fn walk_up(session: &mut Session) -> Result<f64, String> {
    let mut walked_s = 0.0;
    loop {
        let here = session.run("walking up to a skunk", LOOKS_EVERY_S)?;
        walked_s += LOOKS_EVERY_S;
        let animals = resource::<WildlifeWatch>(session).animals;
        let nearest = animals
            .iter()
            .filter(|(species, _, _, _)| *species == Species::Skunk)
            .map(|(_, place, _, _)| session.frame.to_local(place.to_ecef()))
            .map(|at| (at.x - here.east_m, -at.z - here.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
            .ok_or_else(|| format!("no skunk is about in town: {animals:?}"))?;
        let away_m = nearest.0.hypot(nearest.1);
        if resource::<SkunkWatch>(session).sprayed > 0 || away_m < TOUCHES_M {
            session.set(|input| (input.forward, input.sprint) = (0.0, false));
            return Ok(away_m);
        }
        expect(walked_s < WALKS_WITHIN_S, || {
            format!("the player is still {away_m:.1} m from it")
        })?;
        session.set(|input| {
            input.heading_rad = nearest.0.atan2(nearest.1) as f32;
            input.forward = 1.0;
            input.sprint = away_m > 6.0;
        });
    }
}

/// Meets a skunk on `physics` and reports how that went, or says what went wrong.
pub fn check_skunks(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SkunkReport, String> {
    let mut session = by_night(physics(), 0.0)?;
    walk_up(&mut session)?;
    let watch: SkunkWatch = resource(&session);
    expect(watch.sprayed == 0, || {
        format!("a skunk sprayed though none should: {watch:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = by_night(physics(), 2.4)?;
    let sprayed_at_m = walk_up(&mut session)?;
    let watch: SkunkWatch = resource(&session);
    heard_in(&session, &[NoiseKind::SprayCan])?;
    expect(watch.sprayed == 1 && watch.smell == 1, || {
        format!("the player should smell of skunk: {watch:?}")
    })?;
    session.run("hearing of it", 0.2)?;
    let told = session.status().prompt;
    expect(told.contains("skunk sprayed you"), || {
        format!("the player is not told: {told:?}")
    })?;
    // Away from it, so that it does not spray again.
    session.set(|input| {
        input.heading_rad += std::f32::consts::PI;
        (input.forward, input.sprint) = (1.0, true);
    });
    let mut smelt_s = 0.2;
    while resource::<SkunkWatch>(&session).smell > 0 {
        expect(smelt_s < SMELLS_S * 1.5, || {
            "the smell does not go".to_owned()
        })?;
        session.run("smelling of skunk", 0.5)?;
        smelt_s += 0.5;
    }
    frames += session.frames;
    Ok(SkunkReport {
        sprayed_at_m,
        smelt_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_skunk_sprays_who_comes_too_near_and_the_smell_goes() {
        let report = check_skunks(|| Box::new(NullPhysics::new())).unwrap();
        assert!((0.3..3.0).contains(&report.sprayed_at_m), "{report:?}");
        assert!(report.smelt_s > SMELLS_S * 0.8, "{report:?}");
    }
}
