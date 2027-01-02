//! The headless check of the yards where vehicles wait, and of what waits there.
//!
//! The player takes a golf cart from its yard and is seen sitting in it as it hums along at
//! its slow pace. Then they ride a dirt bike over open ground faster than a motorcycle goes
//! there, and swim out to a kayak and paddle it.

use super::strike::resource;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use crate::play::{Yard, YardKind, YardWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// Where the yards are and which way what waits there faces: metres east and north of the
/// start and radians clockwise from north.
const YARDS: [(YardKind, f64, f64, f64); 3] = [
    (YardKind::GolfCarts, 20.0, 20.0, 0.0),
    (YardKind::DirtBikes, -14.0, 20.0, 0.0),
    (YardKind::Kayaks, 50.0, -84.0, std::f64::consts::PI),
];
/// How far under the ground they are said to be, in metres, as where a hill is that whoever
/// wrote them down did not think of.
const TOO_LOW_M: f64 = 400.0;
/// How many wait in each.
const COUNT: u32 = 2;

/// What the check of the yards measured.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct YardReport {
    /// How fast a golf cart went, in metres per second.
    pub cart_m_s: f64,
    /// How fast a dirt bike went over open ground, in metres per second.
    pub dirt_m_s: f64,
    /// How fast a kayak went, in metres per second.
    pub kayak_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Walks or swims to the first of what waits in a yard, takes it and gives what the player
/// is told of it before.
fn take(
    session: &mut Session,
    (at, apart_m): ((f64, f64), f64),
    activity: PlayerActivity,
) -> Result<String, String> {
    let beside = (at.0 - apart_m, at.1);
    walk_to(session, "going to the yard", beside, 0.6, 240.0)?;
    session.run("standing by it", 0.3)?;
    let offered = session.status().prompt;
    session.set(|input| input.use_presses += 1);
    session
        .until("getting on", 3.0, |m| m.activity == activity)
        .map_err(|error| format!("{error} (told {offered:?})"))?;
    Ok(offered)
}

/// Takes one vehicle from each of three yards on `physics` and reports how they went, or
/// says what went wrong.
pub fn check_yards(physics: Box<dyn PhysicsPort>) -> Result<YardReport, String> {
    use PlayerActivity::{Driving, Kayaking, OnFoot, Riding, Swimming};
    let coast = Coast::new()?;
    let yards = YARDS.map(|(kind, east_m, north_m, heading_rad)| Yard {
        name: "A yard".to_owned(),
        kind,
        place: {
            let at = coast.place(east_m, north_m);
            Geodetic {
                height_m: at.height_m - TOO_LOW_M,
                ..at
            }
        },
        heading_rad,
        count: COUNT,
    });
    let mut session = Session::start(physics, coast, |config| {
        config.yards = yards.to_vec();
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the yards being filled", 1.5)?;
    let watch: YardWatch = resource(&session);
    expect(watch.out == YARDS.len() * COUNT as usize, || {
        format!("not everything waits in its yard: {watch:?}")
    })?;
    let mut report = YardReport::default();

    let cart = (YARDS[0].1 - 1.2, YARDS[0].2);
    take(&mut session, (cart, 1.6), Driving)?;
    session.set(|input| input.forward = 1.0);
    let goes = session.run("driving a golf cart", 8.0)?;
    report.cart_m_s = goes.speed_m_s;
    let sits = (session.simulation.server()).is_some_and(|server| {
        let mut looks = server.world().iter::<Appearance>();
        looks.any(|(_, look)| {
            matches!(look, Appearance::Figure { kind, .. } if *kind == StandIn::Sitting)
        })
    });
    expect(sits, || {
        "nobody is seen in the golf cart that is driven".to_owned()
    })?;
    session.set(|input| (input.forward, input.jump) = (0.0, true));
    session.until("stopping", 10.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| (input.jump, input.use_presses) = (false, input.use_presses + 1));
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;

    let bike = (YARDS[1].1 - 0.75, YARDS[1].2);
    let offered = take(&mut session, (bike, 1.0), Riding)?;
    expect(offered == "Press E to ride the dirt bike", || {
        format!("the dirt bike is not offered: {offered:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    let goes = session.run("riding over open ground", 7.0)?;
    drawn_as(&goes, StandIn::Bike)?;
    report.dirt_m_s = goes.speed_m_s;
    session.set(|input| input.forward = -1.0);
    session.until("stopping", 15.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| (input.forward, input.use_presses) = (0.0, input.use_presses + 1));
    session.until("getting off", 3.0, |m| m.activity == OnFoot)?;

    let kayak = (YARDS[2].1 - 1.1, YARDS[2].2);
    let offered = take(&mut session, (kayak, 1.4), Kayaking)?;
    expect(offered == "Press E to take the kayak", || {
        format!("the kayak is not offered: {offered:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    let goes = session.run("paddling", 8.0)?;
    drawn_as(&goes, StandIn::Kayak)?;
    report.kayak_m_s = goes.speed_m_s;
    session.set(|input| input.forward = 0.0);
    session.until("coming to rest", 60.0, |m| m.speed_m_s < 0.8)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 5.0, |m| m.activity == Swimming)?;
    report.frames = session.frames;
    expect(
        (4.0..8.5).contains(&report.cart_m_s)
            && report.dirt_m_s > 12.0
            && (1.2..3.6).contains(&report.kayak_m_s),
        || format!("something does not go as it should: {report:?}"),
    )?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn what_waits_in_the_yards_is_taken_and_goes_as_it_should() {
        let report = check_yards(Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
    }
}
