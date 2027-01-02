//! The headless check of parking meters.
//!
//! The player gets into the car, which stands at a meter, and out again. At noon they are told
//! what the meter costs. Whoever does not pay finds a ticket, and pays it when they get in.
//! Whoever pays at the meter gets none. At night it costs nothing.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::MeterWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the car stands, and where the meter does, in metres east and north of the start.
const CAR_M: (f64, f64) = (3.5, 7.0);
const METER_M: (f64, f64) = (0.5, 7.0);
/// How long a car may stand unpaid in the check, in minutes, and how long to wait until it is
/// too long, in seconds.
const GRACE_MIN: f64 = 0.3;
const TOO_LONG_S: f64 = 25.0;
/// How long an officer takes at most to come and write a ticket after that, in seconds.
const COMES_IN_S: f64 = 40.0;
/// What the player starts with, and what an hour and a ticket cost, in dollars.
const PURSE: f64 = 100.0;
const HOUR: f64 = 2.0;
const TICKET: f64 = 35.0;

/// What the check of parking meters measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeterReport {
    /// What the meters did for whoever did not pay.
    pub unpaid: MeterWatch,
    /// What they did for whoever did.
    pub paid: MeterWatch,
    /// What they did at night.
    pub by_night: MeterWatch,
    /// What whoever did not pay and whoever did had left, in cents.
    pub left_cents: [i64; 2],
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The player gets into the car, and out of it again beside the meter.
fn park(physics: Box<dyn PhysicsPort>, hour: f64) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.meter_at_m = Some(METER_M);
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("economy.starting_money", PURSE),
            ("meter.dollars_an_hour", HOUR),
            ("meter.ticket_dollars", TICKET),
            ("meter.grace_min", GRACE_MIN),
            ("time.fixed_hour", hour),
            ("traffic.density", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(
        &mut session,
        "walking to the car",
        (CAR_M.0 - 1.6, CAR_M.1),
        0.5,
        20.0,
    )?;
    use_once(&mut session)?;
    session.until("getting into the car", 2.0, |m| {
        m.activity == PlayerActivity::Driving
    })?;
    use_once(&mut session)?;
    session.until("getting out", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    session.run("standing beside the car", 1.5)?;
    Ok(session)
}

fn use_once(session: &mut Session) -> Result<(), String> {
    session.set(|input| input.use_presses += 1);
    session.run("using it", 0.5)?;
    Ok(())
}

/// Has the player park at a meter on `physics` and reports how it went, or says what went
/// wrong.
pub fn check_meters(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<MeterReport, String> {
    let mut session = park(physics(), 12.0)?;
    let told = session.status().prompt;
    expect(told.contains("parking meter"), || {
        format!("nobody says that the car stands at a meter: {told:?}")
    })?;
    session.run("doing nothing about it", TOO_LONG_S)?;
    let on_the_way: MeterWatch = resource(&session);
    expect(on_the_way.officers == 1 && on_the_way.tickets == 0, || {
        format!("an officer should be on the way to the car: {on_the_way:?}")
    })?;
    session.run("the officer writing a ticket", COMES_IN_S)?;
    use_once(&mut session)?;
    let unpaid: MeterWatch = resource(&session);
    let left = session.status().money_cents;
    expect(
        unpaid
            == MeterWatch {
                paid: 0,
                tickets: 1,
                settled: 1,
                officers: 1,
            }
            && left == 6_500,
        || format!("whoever did not pay should pay one ticket: {unpaid:?}, {left} cents left"),
    )?;
    let mut frames = session.frames;
    drop(session);

    let mut session = park(physics(), 12.0)?;
    let beside = (METER_M.0 + 0.6, METER_M.1);
    walk_to(&mut session, "walking to the meter", beside, 0.3, 12.0)?;
    session.run("words fading", 7.0)?;
    let offered = session.status().prompt;
    expect(offered.contains("pay for an hour"), || {
        format!("the meter takes no money: {offered:?}")
    })?;
    use_once(&mut session)?;
    session.run("leaving the car there", TOO_LONG_S + COMES_IN_S)?;
    let paid: MeterWatch = resource(&session);
    let left_paid = session.status().money_cents;
    expect(
        paid == MeterWatch {
            paid: 1,
            tickets: 0,
            settled: 0,
            officers: 0,
        } && left_paid == 9_800,
        || format!("whoever paid should have no ticket: {paid:?}, {left_paid} cents left"),
    )?;
    frames += session.frames;
    drop(session);

    let mut session = park(physics(), 22.0)?;
    session.run("a car left there at night", TOO_LONG_S)?;
    let by_night: MeterWatch = resource(&session);
    expect(by_night == MeterWatch::default(), || {
        format!("a meter costs nothing at night: {by_night:?}")
    })?;
    Ok(MeterReport {
        unpaid,
        paid,
        by_night,
        left_cents: [left, left_paid],
        frames: frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn whoever_parks_at_a_meter_pays_or_finds_a_ticket() {
        let report = check_meters(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.left_cents, [6_500, 9_800], "{report:?}");
    }
}
