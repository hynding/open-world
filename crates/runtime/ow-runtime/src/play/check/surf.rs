//! The headless check of surfing.
//!
//! Breakers run north onto the made-up beach. A player with a board
//! swims out, paddles for the beach, is picked up by a breaker, trims
//! along its face and rides it to the shallows. They go out again,
//! catch another and come off it. A player without a board paddles
//! through a breaker and is left where they are.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use crate::play::{PlayConfig, SurfWatch};
use ow_ocean::SurfRules;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// How far out the surfer swims: metres east and north of the start,
/// where the made-up sea is about 4.5 m deep, well clear of the moored boats.
const OUT_AT_M: (f64, f64) = (24.0, -92.0);
/// The deepest water a breaker can be caught in for this check, in
/// metres: deeper than as shipped, because the made-up beach is steep.
const CATCH_DEPTH_M: f64 = 5.5;
/// How far behind the surfer the breaker is that they start to paddle for, at the least
/// and at the most, in metres: they have to turn round first.
const COMES_FROM_M: (f64, f64) = (14.0, 18.0);

/// What the check of surfing measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfReport {
    /// How deep the water was where the first wave was caught, in metres.
    pub caught_in_m: f64,
    /// How far the first ride went over the water, in metres.
    pub ride_m: f64,
    /// How far along the face the surfer trimmed, in metres east.
    pub trimmed_m: f64,
    /// The speed over the water on the wave, in metres per second.
    pub speed_m_s: f64,
    /// The tallest face shown, in metres.
    pub tallest_face_m: f64,
    /// How far the second ride went before the surfer came off, in metres.
    pub came_off_after_m: f64,
    /// How many frames the first session took.
    pub frames: u32,
}

fn surf(session: &Session) -> SurfWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SurfWatch>())
        .copied()
        .unwrap_or_default()
}

fn rules_for(config: &mut PlayConfig) {
    // The made-up beach faces south.
    let _ = config.rules.set("surf.toward_deg", 0.0);
    let _ = config.rules.set("surf.catch_depth_m", CATCH_DEPTH_M);
}

/// Swims out, turns for the beach and paddles until a breaker has had
/// time to come. Returns the moment the player was picked up, if they
/// were, and the tallest face shown meanwhile.
fn paddle_for_a_wave(
    session: &mut Session,
    rules: &SurfRules,
) -> Result<(Option<super::Moment>, f64), String> {
    walk_to(session, "swimming out", OUT_AT_M, 2.0, 60.0)?;
    // Off again as the next one comes up behind, as a surfer does.
    for _ in 0..(rules.period_s * super::RATE_HZ) as u32 {
        let now = session.simulation.server().map(|server| server.clock());
        let seconds = now.map_or(0.0, |clock| clock.simulated_seconds());
        // The beach is to the north.
        let behind_m = OUT_AT_M.1 - rules.crest_along_m(0, seconds);
        if (COMES_FROM_M.0..COMES_FROM_M.1).contains(&behind_m.rem_euclid(rules.spacing_m())) {
            break;
        }
        session.step()?;
    }
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let mut tallest: f64 = 0.0;
    for _ in 0..((rules.period_s + 2.0) * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        tallest = tallest.max(surf(session).tallest_face_m);
        if moment.activity == PlayerActivity::Surfing {
            return Ok((Some(moment), tallest));
        }
    }
    Ok((None, tallest))
}

/// Surfs on the adapters `physics` makes and reports how it went, or
/// says what went wrong.
pub fn check_surf(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SurfReport, String> {
    use PlayerActivity::{OnFoot, Surfing};
    let rules = SurfRules {
        catch_depth_m: CATCH_DEPTH_M,
        ..SurfRules::default()
    };
    let mut session = Session::start(physics(), Coast::new()?, rules_for)?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;

    // Out, round, and onto a wave.
    let (caught, tallest_face_m) = paddle_for_a_wave(&mut session, &rules)?;
    let caught = caught.ok_or_else(|| {
        format!(
            "no wave picked up a surfer paddling for the beach: {:?}",
            surf(&session)
        )
    })?;
    let seen = surf(&session);
    expect(seen.rides == 1 && seen.breakers_shown > 0, || {
        format!("a wave was caught but the surf does not say so: {seen:?}")
    })?;
    expect(
        seen.last_caught_depth_m > rules.end_depth_m && seen.last_caught_depth_m <= CATCH_DEPTH_M,
        || {
            format!(
                "a wave was caught in {:.1} m of water",
                seen.last_caught_depth_m
            )
        },
    )?;
    expect(
        tallest_face_m > 0.5 && tallest_face_m <= rules.height_m + 1e-6,
        || format!("the tallest face shown was {tallest_face_m:.2} m"),
    )?;

    // Along the face to the east, all the way in.
    session.set(|input| input.right = 1.0);
    let riding = session.run("riding the wave", 1.0)?;
    drawn_as(&riding, StandIn::Surfer)?;
    let wave_m_s = rules.speed_m_s.hypot(rules.trim_m_s);
    expect(
        riding.activity == Surfing && (riding.speed_m_s - wave_m_s).abs() < 0.8,
        || format!("a surfer trimming along a wave should do {wave_m_s:.1} m/s: {riding:?}"),
    )?;
    expect((0.0..=1.0).contains(&riding.height_m), || {
        format!("the surfer is not on the water: {riding:?}")
    })?;
    let prompt = session.status().prompt;
    expect(prompt.contains("comes off"), || {
        format!("a surfer is not told how to come off: {prompt:?}")
    })?;
    let ashore = session.until("riding to the shallows", 15.0, |m| m.activity != Surfing)?;
    session.run("the ride ending", 0.2)?;
    let done = surf(&session);
    expect(done.ridden_out == 1 && done.riding == 0, || {
        format!("the ride did not end in the shallows: {done:?}")
    })?;
    expect(
        ashore.north_m > caught.north_m + 5.0 && ashore.east_m > caught.east_m + 2.0,
        || format!("the wave did not carry the surfer in and along: {caught:?} then {ashore:?}"),
    )?;
    expect(done.last_ride_m > 6.0, || {
        format!("the ride was {:.1} m long", done.last_ride_m)
    })?;
    let told = session.status().prompt;
    expect(told.contains("rode the wave"), || {
        format!("the surfer was not told how the ride went: {told:?}")
    })?;
    expect(session.status().health > 0.99, || {
        "the ride hurt".to_owned()
    })?;

    // Out again, onto another, and off it.
    session.set(|input| input.right = 0.0);
    let (again, _) = paddle_for_a_wave(&mut session, &rules)?;
    again.ok_or_else(|| format!("no second wave came: {:?}", surf(&session)))?;
    session.run("riding a moment", 0.5)?;
    session.set(|input| {
        input.crouch = true;
        input.forward = 0.0;
    });
    let off = session.run("coming off", 0.5)?;
    session.set(|input| input.crouch = false);
    let after = surf(&session);
    expect(
        off.activity != Surfing && after.rides == 2 && after.ridden_out == 1,
        || format!("the surfer did not come off the second wave: {off:?}, {after:?}"),
    )?;
    let frames = session.frames;

    // Without a board the breakers pass.
    let mut bare = Session::start(physics(), Coast::new()?, |config| {
        rules_for(config);
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    bare.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (picked_up, _) = paddle_for_a_wave(&mut bare, &rules)?;
    expect(picked_up.is_none() && surf(&bare).rides == 0, || {
        "a wave picked up a swimmer with no board".to_owned()
    })?;

    Ok(SurfReport {
        caught_in_m: seen.last_caught_depth_m,
        ride_m: done.last_ride_m,
        trimmed_m: ashore.east_m - caught.east_m,
        speed_m_s: riding.speed_m_s,
        tallest_face_m,
        came_off_after_m: after.last_ride_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_surfer_catches_a_wave_rides_it_in_and_comes_off_another() {
        let report = check_surf(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.ride_m > report.came_off_after_m, "{report:?}");
    }
}
