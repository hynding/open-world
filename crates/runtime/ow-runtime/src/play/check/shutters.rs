//! The headless check of a shop that shuts for the night.
//!
//! The player is in the shop as it shuts. Its keeper serves until they have left the counter;
//! then the shutter comes down behind them, and says when the shop is open. In the morning it
//! goes up and the keeper is back. Somebody left inside a shut shop is let out.

use super::fixtures::{face, step_to};
use super::strike::resource;
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, expect};
use crate::play::ShutterWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the doorway of the shop is, in metres north of the start.
const DOOR_NORTH_M: f64 = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
/// How far before the doorway the player waits, and how far behind it, in metres.
const BEFORE_M: f64 = 4.0;
const WITHIN_M: f64 = 2.6;
/// When the made-up shop opens and shuts, as hours of the day.
const OPENS_AT_H: f64 = 7.0;
const SHUTS_AT_H: f64 = 22.0;
/// How long before those the sessions begin, in seconds.
const AHEAD_S: f64 = 30.0;
const HOUR_S: f64 = 3600.0;
/// How long a shutter may take to be down or up, in seconds.
const MOVES_WITHIN_S: f64 = 15.0;

/// What the check of a shop that shuts measured. Times are in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShuttersReport {
    /// How long after the player had left the shutter was down.
    pub down_s: f64,
    /// How long after the shop opened the shutter was gone.
    pub up_s: f64,
    /// How near the doorway a player came who walked at the shutter, in metres.
    pub stopped_m: f64,
    /// How many frames the check took.
    pub frames: u32,
}

fn begin(physics: Box<dyn PhysicsPort>, hour: f64, north_m: f64) -> Result<Session, String> {
    let coast = Coast::with_town()?;
    let start = coast.place(SHOP_EAST_M, north_m);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.set_local_hour(hour);
        for (rule, value) in [
            ("time.fixed_hour", -1.0),
            ("time.speed", 1.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
            ("daily.shopping", 0.0),
            ("tenancy.enabled", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the shops being looked at", 1.0)?;
    Ok(session)
}

fn watch(session: &Session) -> ShutterWatch {
    resource(session)
}

/// Waits until the shutters are as they are to be, and says how long that took in seconds.
fn wait_for(
    session: &mut Session,
    what: &str,
    within_s: f64,
    is_so: impl Fn(&ShutterWatch) -> bool,
) -> Result<f64, String> {
    let mut waited_s = 0.0;
    while !is_so(&watch(session)) {
        expect(waited_s < within_s, || {
            format!("{what} not within {within_s} s: {:?}", watch(session))
        })?;
        session.run(what, 0.25)?;
        waited_s += 0.25;
    }
    Ok(waited_s)
}

/// Shuts a shop and opens it again with the engines that `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_shutters(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<ShuttersReport, String> {
    let is_down = |watch: &ShutterWatch| {
        watch.shutters.len() == 1 && watch.shutters[0].2 <= 0.0 && watch.keepers_away == 1
    };
    let is_gone = |watch: &ShutterWatch| *watch == ShutterWatch::default();
    let begins = SHUTS_AT_H - AHEAD_S / HOUR_S;
    let mut session = begin(physics(), begins, DOOR_NORTH_M - BEFORE_M)?;
    expect(is_gone(&watch(&session)), || {
        format!("an open shop is shut: {:?}", watch(&session))
    })?;
    let at = |north_m| (SHOP_EAST_M, DOOR_NORTH_M + north_m);
    step_to(&mut session, "going in", at(WITHIN_M), 0.5, 20.0)?;
    session.run("the hour passing", AHEAD_S)?;
    expect(is_gone(&watch(&session)), || {
        format!("shut up with a player in it: {:?}", watch(&session))
    })?;
    // Far enough from the counter that nobody is waited for.
    step_to(&mut session, "going out", at(-10.0), 0.6, 30.0)?;
    let down_s = wait_for(&mut session, "shutting", MOVES_WITHIN_S, is_down)?;

    step_to(&mut session, "going back", at(-1.2), 0.5, 30.0)?;
    let prompt = session.status().prompt;
    expect(
        prompt.ends_with("is closed. It is open from 7 to 22."),
        || format!("at the shutter: {prompt:?}"),
    )?;
    let collides = physics().capabilities().collisions;
    let mut stopped_m = 0.0;
    if collides {
        face(&mut session, 0.0)?;
        session.set(|input| input.forward = 1.0);
        let end = session.run("walking at the shutter", 3.0)?;
        session.set(|input| input.forward = 0.0);
        stopped_m = DOOR_NORTH_M - end.north_m;
        expect(stopped_m > 0.0, || {
            format!("walked through a shutter: {end:?}")
        })?;
    }
    expect(is_down(&watch(&session)), || {
        format!("opened from outside: {:?}", watch(&session))
    })?;
    let mut frames = session.frames;
    drop(session);

    let begins = OPENS_AT_H - AHEAD_S / HOUR_S;
    let mut session = begin(physics(), begins, DOOR_NORTH_M - BEFORE_M)?;
    expect(is_down(&watch(&session)), || {
        format!("open before its hours: {:?}", watch(&session))
    })?;
    session.run("the morning", AHEAD_S - 2.0)?;
    let up_s = wait_for(&mut session, "opening", MOVES_WITHIN_S, is_gone)?;
    frames += session.frames;
    drop(session);

    // Whoever is in there by night, by a window or from a saved game, gets out.
    let mut session = begin(physics(), 2.0, DOOR_NORTH_M + WITHIN_M)?;
    let out = step_to(&mut session, "getting out", at(-BEFORE_M), 0.6, 30.0)?;
    wait_for(&mut session, "shutting again", MOVES_WITHIN_S, is_down)?;
    expect(out.north_m < DOOR_NORTH_M, || format!("shut in: {out:?}"))?;
    Ok(ShuttersReport {
        down_s,
        up_s,
        stopped_m,
        frames: frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_shop_shuts_for_the_night_on_the_null_engine() {
        let report = check_shutters(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.down_s < MOVES_WITHIN_S, "{report:?}");
    }
}
