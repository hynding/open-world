//! The headless check of a boat that is towed in.
//!
//! A mission puts out a dinghy that is to be brought home. The player takes the motorboat and
//! comes by it: from then on it is on a line behind them, goes where they go, and slows them
//! down. When they leave the helm the line is gone, and the dinghy lies where it is.

use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Boating, OnFoot};
use ow_session::{Appearance, PrimitiveShape, StandIn};

/// Where somebody waits for the player, where the motorboat is and where the dinghy lies, in
/// metres east and north of the start.
const ADA_M: (f64, f64) = (0.0, -8.0);
const BOAT_M: (f64, f64) = (0.0, -80.0);
const DINGHY_M: (f64, f64) = (10.0, -110.0);
/// How far behind it may be from middle to middle, in metres.
const BEHIND_M: f64 = 17.0;
/// How fast the motorboat still is with it, in metres per second.
const TOWS_BELOW_M_S: f64 = 12.0;
/// How thick the line is drawn at the most, in metres.
const LINE_BELOW_M: f32 = 0.05;
/// How long the player tows, in seconds.
const TOWS_S: f64 = 15.0;

const ADRIFT: &str = "scenario adrift\ntitle Adrift\nstart {A} 0\n\
    place dinghy {B} 90 tow\n\
    cast ada {A} 0 | Ada Fennimore\n\
    step talk ada | Talk to Ada.\n\
    say My dinghy is out there.\n\
    answer I will bring her in.\n\
    step reach {B} 5 | Go out to her.\n\
    step near ada 3 1 | Bring her in.\n\
    then home\n\
    end home | She is home.\n";

/// What the check of a boat in tow measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoatTowReport {
    /// How far the dinghy went, in metres.
    pub went_m: f64,
    /// How far it was behind the player at the end, in metres.
    pub behind_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where the dinghy of the mission is, and whether a line is drawn to it.
fn dinghy(session: &Session, near: Geodetic) -> Result<(Geodetic, bool), String> {
    let client = session.simulation.client().ok_or("there is no client")?;
    let entities = &client.snapshot().entities;
    let place = entities
        .iter()
        .filter(|it| {
            matches!(it.appearance, Appearance::Figure { kind, .. } if kind == StandIn::Dinghy)
        })
        .map(|it| it.transform.translation)
        .min_by(|a, b| {
            let off = |at: &ow_math::DVec3| at.distance(near.to_ecef());
            off(a).total_cmp(&off(b))
        })
        .ok_or("no dinghy is out there")?;
    let is_line = entities.iter().any(|it| {
        matches!(it.appearance, Appearance::Primitive { shape: PrimitiveShape::Cuboid, size, .. }
            if size.x < LINE_BELOW_M && size.z == 1.0)
    });
    Ok((Geodetic::from_ecef(place), is_line))
}

/// Has a player tow a dinghy on the engine `physics` makes and reports how it went, or says what
/// went wrong.
pub fn check_boat_tow(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BoatTowReport, String> {
    let coast = Coast::new()?;
    let lies = coast.place(DINGHY_M.0, DINGHY_M.1);
    let mission = super::missions::on_the_coast(ADRIFT, &[ADA_M, DINGHY_M])?;
    let mut session = Session::start(physics(), coast, |config| {
        config.missions = vec![mission];
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "walking to Ada", ADA_M, 1.8, 30.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("talking to her", 0.5)?;
    let line = choice_for(&session.status(), "I will bring her in.")?;
    choose(&mut session, line)?;

    walk_to(&mut session, "swimming out", BOAT_M, 4.2, 180.0)?;
    let (first, is_tied) = dinghy(&session, lies)?;
    expect(!is_tied, || {
        "it is on a line before anybody came".to_owned()
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("taking the helm", 3.0, |m| m.activity == Boating)?;
    session.set(|input| input.forward = 1.0);
    let tows = session.run("towing her", TOWS_S)?;
    let (now, is_tied) = dinghy(&session, session.coast.place(tows.east_m, tows.north_m))?;
    expect(is_tied, || {
        format!("nothing ties the dinghy to the boat: {tows:?}")
    })?;
    let went_m = now.to_ecef().distance(first.to_ecef());
    let boat = session.coast.place(tows.east_m, tows.north_m);
    let behind_m = now.to_ecef().distance(boat.to_ecef());
    expect(went_m > 25.0 && behind_m < BEHIND_M, || {
        format!("the dinghy went {went_m} m and is {behind_m} m behind")
    })?;
    expect(tows.speed_m_s < TOWS_BELOW_M_S, || {
        format!("it weighs nothing: {tows:?}")
    })?;

    session.set(|input| input.forward = 0.0);
    session.until("drifting to a stop", 90.0, |m| m.speed_m_s < 2.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("leaving the helm", 5.0, |m| m.activity != Boating)?;
    session.run("the line being let go", 1.0)?;
    let (_, is_tied) = dinghy(&session, now)?;
    expect(!is_tied, || "the line stays".to_owned())?;
    Ok(BoatTowReport {
        went_m,
        behind_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_dinghy_is_towed_on_the_null_engine() {
        check_boat_tow(|| Box::new(NullPhysics::new())).unwrap();
    }
}
