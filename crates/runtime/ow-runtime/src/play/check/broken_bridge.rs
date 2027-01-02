//! The headless check of a part of a bridge that comes down.
//!
//! Somebody stops on a bridge over a motorway. The part they are on gives way, and has to take
//! them and their car down with it, and their map has to lose it. Then traffic runs on both
//! roads as the same part falls: whoever is on it goes down with it, and after that nobody
//! drives over the gap or through what lies on the motorway. It is kept in a saved game, and
//! days later, with nobody near, it is back and the traffic with it.

use super::sound::heard_in;
use super::{BRIDGE_UP_M, Coast, Moment, Session, coast_height_m, expect, lock};
use crate::play::{BreakBridge, BridgeWatch, MendBridges};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, OnFoot};
use ow_sound::NoiseKind;

/// How long the roads are given to fill, and how long traffic is watched, in seconds.
const SETTLE_SECONDS: f64 = 15.0;
const WATCH_SECONDS: f64 = 50.0;
/// How near to the middle of the part that fell nobody drives, in metres.
const CLEAR_M: f64 = 6.0;
/// How far a part that became a ramp is down on the whole at least, in metres.
const DOWN_LEAST_M: f64 = 2.0;
/// How long a part takes at most to have come down, in seconds.
const FALLS_WITHIN_S: f64 = 12.0;

/// What the check measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrokenBridgeReport {
    /// How far the player went down with the part, in metres. `None` on an adapter without
    /// solid meshes, where there is no deck.
    pub rode_down_m: Option<f64>,
    /// How many vehicles in traffic went down with it.
    pub carried: u32,
    /// How many ticks a vehicle spent at the gap.
    pub at_gap: u32,
    /// How many ticks vehicles drove over the bridge at the place again once it was mended.
    pub after: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn coast() -> Result<Coast, String> {
    let mut coast = Coast::new()?;
    coast.bridge = true;
    Ok(coast)
}

fn watch_of(session: &Session) -> BridgeWatch {
    session.watched()
}

/// Has the part nearest to the middle of the bridge give way.
fn break_it(session: &mut Session) -> Result<(), String> {
    let (east_m, north_m) = super::BRIDGE_MIDDLE_M;
    let at = session.coast.place(east_m, north_m);
    let at = Geodetic {
        height_m: coast_height_m(north_m) + BRIDGE_UP_M,
        ..at
    };
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(BreakBridge { at, within_m: 30.0 });
    Ok(())
}

/// Waits until so many parts have come to lie.
fn lies(session: &mut Session) -> Result<Moment, String> {
    for _ in 0..(FALLS_WITHIN_S * 2.0) as u32 {
        let now = session.run("the bridge falling", 0.5)?;
        if watch_of(session).fallen > 0 {
            return Ok(now);
        }
    }
    let watch = watch_of(session);
    Err(format!("no part of the bridge came down: {watch:?}"))
}

/// How many pieces of a bridge the client shows, and how many parts it has been told of.
fn shown(session: &Session) -> (usize, usize) {
    let shared = lock(&session.shared);
    (shared.bridge_pieces, shared.mods.bridges_down.len())
}

/// Drives to the middle of the bridge and goes down with it. Returns how far, in metres.
fn ride_down(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut session = Session::start(physics, coast()?, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 0.6);
    let (_, middle_m) = super::BRIDGE_MIDDLE_M;
    session.until("driving up onto the bridge", 60.0, |m| {
        m.north_m >= middle_m - 12.0
    })?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping on the bridge", 10.0, |m| m.speed_m_s < 0.5)?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    let before = session.run("standing on the bridge", 1.0)?;
    break_it(&mut session)?;
    lies(&mut session)?;
    let after = session.run("lying where it fell", 3.0)?;
    let down_m = before.height_m - after.height_m;
    expect((1.0..BRIDGE_UP_M + 0.5).contains(&down_m), || {
        format!("the car went {down_m:.2} m down with the bridge: {before:?} {after:?}")
    })?;
    expect(after.activity == Driving && after.health > 0.3, || {
        format!("nobody came through it: {after:?}")
    })?;
    let (pieces, told) = shown(&session);
    expect(pieces >= 1 && told == 1, || {
        format!("the client shows {pieces} pieces and knows of {told} parts")
    })?;
    heard_in(&session, &[NoiseKind::SpanCracks, NoiseKind::SpanFalls])?;
    Ok((down_m, session.frames))
}

/// Whoever goes on with a save finds the part lying where it fell, and no new fall is told.
fn is_down_again(physics: Box<dyn PhysicsPort>, save: ow_session::SaveGame) -> Result<(), String> {
    let mut session = Session::start(physics, coast()?, |config| config.load = Some(save))?;
    session.run("going on with a save", 4.0)?;
    let watch = watch_of(&session);
    let (pieces, told) = shown(&session);
    expect(
        watch.down.len() == 1 && watch.fallen == 0 && pieces >= 1 && told == 1,
        || format!("after a save: {watch:?}, {pieces} pieces, {told} parts"),
    )
}

/// How many cars there are by the middle of the bridge, at the height of its road or anywhere
/// under it.
fn at_the_middle(session: &Session, within_m: f64) -> (u32, u32) {
    let (east_m, north_m) = super::BRIDGE_MIDDLE_M;
    let level_m = coast_height_m(north_m) + BRIDGE_UP_M;
    let (mut over, mut under) = (0, 0);
    for place in lock(&session.shared).traffic.iter() {
        let local = session.frame.to_local(place.to_ecef());
        if (local.x - east_m).abs() > within_m || (-local.z - north_m).abs() > within_m {
            continue;
        }
        if (place.height_m - level_m).abs() < 1.2 {
            over += 1;
        } else {
            under += 1;
        }
    }
    (over, under)
}

/// Has a bridge fall and be mended while traffic runs on both roads, on the adapter `physics`
/// makes, and somebody ride down with one, and reports how it went or what went wrong.
pub fn check_broken_bridge(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<BrokenBridgeReport, String> {
    let mut report = BrokenBridgeReport {
        rode_down_m: None,
        carried: 0,
        at_gap: 0,
        after: 0,
        frames: 0,
    };
    let can = physics().capabilities();
    if can.triangle_meshes && can.collisions {
        let (down_m, frames) = ride_down(physics())?;
        report.rode_down_m = Some(down_m);
        report.frames += frames;
    }
    let mut session = Session::start(physics(), coast()?, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 2.0),
            ("traffic.wreck_cleared_s", 20.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the roads filling", SETTLE_SECONDS)?;
    for _ in 0..60 {
        if at_the_middle(&session, CLEAR_M).0 > 0 {
            break;
        }
        session.run("somebody driving over the bridge", 0.5)?;
    }
    break_it(&mut session)?;
    lies(&mut session)?;
    let watch = watch_of(&session);
    report.carried = watch.carried;
    let middle = watch.down.first().copied().ok_or("no part is down")?;
    let lowest_m = (watch.pieces.iter())
        .map(|at| Geodetic::from_ecef(*at).height_m)
        .fold(f64::MAX, f64::min);
    expect(middle.height_m - lowest_m >= DOWN_LEAST_M, || {
        format!("it is hardly down: {watch:?}")
    })?;
    let save = session.saved()?;
    expect(save.bridges.len() == 1, || {
        format!("a save keeps {} parts", save.bridges.len())
    })?;
    is_down_again(physics(), save)?;
    session.run("the last ones going", 20.0)?;
    for _ in 0..(WATCH_SECONDS * 4.0) as u32 {
        session.run("driving round the gap", 0.25)?;
        let (over, under) = at_the_middle(&session, CLEAR_M);
        report.at_gap += over + under;
    }
    expect(report.at_gap == 0, || {
        format!("somebody drives where the bridge is down: {report:?}")
    })?;
    // Another day it is back, and so is the traffic.
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(MendBridges);
    session.run("the bridge being mended", 3.0)?;
    let watch = watch_of(&session);
    let (pieces, told) = shown(&session);
    expect(
        watch.mended == 1 && watch.down.is_empty() && (pieces, told) == (0, 0),
        || format!("it has not been mended: {watch:?}, {pieces} pieces, {told} parts"),
    )?;
    for _ in 0..(WATCH_SECONDS * 2.0) as u32 {
        session.run("driving over it again", 0.5)?;
        report.after += at_the_middle(&session, CLEAR_M).0;
    }
    expect(report.after > 0, || {
        format!("nobody drives over the bridge again: {report:?}")
    })?;
    report.frames += session.frames;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_part_of_a_bridge_falls_and_is_mended() {
        let report = check_broken_bridge(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.at_gap == 0 && report.after > 0, "{report:?}");
    }
}
