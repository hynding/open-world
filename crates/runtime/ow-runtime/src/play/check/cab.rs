//! The headless check of cabs.
//!
//! A player where roads meet calls one. It comes along the roads and stops by them; they get
//! in, pay, and are driven to where they asked for. Another gets out on the way, and a third
//! does not want to sit through the ride and is there at once.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{CabStop, TrafficWatch};
use ow_geo::LocalFrame;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnBus, OnFoot};

/// Where the player stands who calls it, and where they want to go, in metres east and north
/// of the start.
const CALLS_AT_M: (f64, f64) = (48.0, 100.0);
const GOES_TO_M: (f64, f64) = (-150.0, 146.0);
/// How long a cab may take to come, and the ride, in seconds.
const COMES_WITHIN_S: f64 = 120.0;
const RIDE_S: f64 = 150.0;
/// What the ride costs at least, in cents.
const LEAST_CENTS: i64 = 310;
/// How far from where they asked for a player may be set down, in metres.
const SET_DOWN_M: f64 = 25.0;

/// What the check of cabs measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CabReport {
    /// How long the cab took to come, and the ride, in seconds.
    pub took_s: (f64, f64),
    /// How fast it drove at the most, in metres per second.
    pub top_speed_m_s: f64,
    /// What the ride cost, in cents.
    pub fare_cents: i64,
    /// How far from where they asked for the player was set down, in metres.
    pub set_down_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has a player call a cab and get in. Returns how long it took to come, in seconds, and what
/// the ride cost, in cents.
fn calls(physics: Box<dyn PhysicsPort>) -> Result<(Session, f64, i64), String> {
    let coast = Coast::with_crossroads()?;
    let stop = CabStop {
        name: "The far end".to_owned(),
        place: coast.place(GOES_TO_M.0, GOES_TO_M.1),
        heading_rad: 0.0,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.cab_stops = vec![stop];
        for (rule, value) in [
            // The made-up roads are short.
            ("cab.least_m", 100.0),
            ("emergency.calls_an_hour", 0.0),
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("time.fixed_hour", 17.0),
            ("traffic.density", 0.3),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "to the road", CALLS_AT_M, 1.5, 60.0)?;
    session.run("the roads filling", 2.0)?;
    let had = session.status().money_cents;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let line = choice_for(&session.status(), "cab")?;
    let offers = choose(&mut session, line)?;
    let line = choice_for(&offers, "The far end")?;
    choose(&mut session, line)?;
    let mut waited_s = 0.0;
    let door = loop {
        let watch: TrafficWatch = resource(&session);
        if let Some(door) = watch.cab_door {
            break door;
        }
        expect(waited_s < COMES_WITHIN_S, || {
            format!("no cab came: {:?} {watch:?}", session.status())
        })?;
        session.run("waiting for the cab", 0.5)?;
        waited_s += 0.5;
    };
    let door = LocalFrame::at(session.coast.place(0.0, 0.0)).to_local(door.to_ecef());
    let door = (door.x, -door.z);
    walk_to(&mut session, "to the cab", door, 1.0, 30.0)?;
    // The driver has a word first.
    let mut stood_s = 0.0;
    while !session.status().prompt.contains("get in the cab: $") {
        expect(stood_s < 10.0, || {
            format!("by the cab they are told {:?}", session.status().prompt)
        })?;
        session.run("standing by it", 0.5)?;
        stood_s += 0.5;
    }
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 1.0, |m| m.activity == OnBus)?;
    session.run("the driver taking the fare", 0.2)?;
    let paid_cents = had - session.status().money_cents;
    expect(paid_cents > LEAST_CENTS, || {
        format!("the ride cost {paid_cents} cents")
    })?;
    Ok((session, waited_s, paid_cents))
}

/// Calls cabs on `physics` and reports how it went, or says what went wrong.
pub fn check_cab(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CabReport, String> {
    let away_m = |east_m: f64, north_m: f64| (east_m - GOES_TO_M.0).hypot(north_m - GOES_TO_M.1);
    let mut started = calls(physics())?;
    let session = &mut started.0;
    let before = session.frames;
    let mut top_speed_m_s: f64 = 0.0;
    let there = session.until("riding there", RIDE_S, |m| {
        top_speed_m_s = top_speed_m_s.max(m.speed_m_s);
        m.activity == OnFoot
    })?;
    let ride_s = f64::from(session.frames - before) / super::RATE_HZ;
    let set_down_m = away_m(there.east_m, there.north_m);
    expect(set_down_m < SET_DOWN_M && top_speed_m_s > 3.0, || {
        format!("set down {set_down_m:.0} m from there, at most {top_speed_m_s:.1} m/s")
    })?;
    let watch: TrafficWatch = resource(session);
    expect(watch.got_in_cab == 1 && watch.got_out_of_cab == 1, || {
        format!("one ride was taken: {watch:?}")
    })?;
    session.run("the cab driving off", 3.0)?;
    let watch: TrafficWatch = resource(session);
    expect(watch.cab_door.is_none(), || {
        "the cab stayed after the ride".to_owned()
    })?;
    let fare_cents = started.2;
    let mut frames = started.0.frames;
    let took_s = (started.1, ride_s);
    drop(started);

    // Out again on the way.
    let (mut session, ..) = calls(physics())?;
    session.until("driving", 40.0, |m| m.speed_m_s > 3.0)?;
    session.set(|input| input.use_presses += 1);
    let out = session.until("getting out on the way", 40.0, |m| m.activity == OnFoot)?;
    let still_m = away_m(out.east_m, out.north_m);
    expect(still_m > SET_DOWN_M && out.health > 0.99, || {
        format!("got out {still_m:.0} m from the end: {out:?}")
    })?;
    frames += session.frames;
    drop(session);

    // And there at once.
    let (mut session, ..) = calls(physics())?;
    let paid = session.status().money_cents;
    session.run("sitting in it", 1.0)?;
    session.set(|input| input.push_presses += 1);
    let there = session.until("being there at once", 5.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 1.0)?;
    let from_m = away_m(there.east_m, there.north_m);
    expect(
        from_m < 60.0 && session.status().money_cents == paid,
        || {
            format!(
                "{from_m:.0} m from there, with {paid} cents and then {}",
                session.status().money_cents
            )
        },
    )?;
    frames += session.frames;
    Ok(CabReport {
        took_s,
        top_speed_m_s,
        fare_cents,
        set_down_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_cab_comes_and_drives_a_player_on_the_null_engine() {
        let report = check_cab(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.took_s.1 > 10.0, "{report:?}");
    }
}
