//! The headless check of having a car brought.
//!
//! A player who has driven nothing has nothing brought. Then they drive the car a
//! little way, take a cab to the other end of the made-up coast, phone for the car,
//! pay, and drive off in it there.

use super::phone;
use super::town::{choice_for, choose};
use super::{Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// What the player has on them, in dollars.
const HAS_DOLLARS: f64 = 60.0;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 40.0;

/// What the check of having a car brought measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FetchReport {
    /// What it cost, in cents.
    pub cost_cents: i64,
    /// How long it took to come, in seconds.
    pub came_after_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Asks for the car, with the phone out, and gives what the phone says then.
fn ask(session: &mut Session) -> Result<String, String> {
    let line = choice_for(&session.status(), "car brought")?;
    let status = choose(session, line)?;
    Ok(format!("{:?} {:?}", status.panel, status.prompt))
}

/// Has a car brought on `physics` and reports how it went, or says what went wrong.
pub fn check_fetch(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FetchReport, String> {
    let mut session = phone::start(physics(), HAS_DOLLARS)?;
    let says = ask(&mut session)?;
    expect(says.contains("not driven a car"), || {
        format!("a car nobody has driven is sent for: {says}")
    })?;
    session.set(|input| input.phone_presses += 1);
    let stood = session.run("putting the phone away", 0.3)?;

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
    session.until("getting into the car", 1.0, |m| {
        m.activity == PlayerActivity::Driving
    })?;
    session.run("sitting in it", 1.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let says = ask(&mut session)?;
    expect(says.contains("close by"), || {
        format!("a car beside them is sent for: {says}")
    })?;

    // To the other end of the coast.
    choose(&mut session, 3)?;
    let line = choice_for(&session.status(), "Farther places")?;
    choose(&mut session, line)?;
    let line = choice_for(&session.status(), "The far end")?;
    let left = session.run("reading", 0.1)?;
    choose(&mut session, line)?;
    session.until("the cab taking them there", WITHIN_S, |m| {
        m.activity == PlayerActivity::OnFoot && m.distance_m(&left) > 150.0
    })?;
    session.run("getting out of the cab", 1.0)?;

    let before = session.status().money_cents;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out there", 0.3)?;
    let says = ask(&mut session)?;
    expect(says.contains("on its way"), || {
        format!("the car is not sent for: {says}")
    })?;
    let mut came_after_s = 0.0;
    while session.status().money_cents == before {
        expect(came_after_s < WITHIN_S, || {
            "the car was never brought".to_owned()
        })?;
        session.run("waiting for it", 0.5)?;
        came_after_s += 0.5;
    }
    let cost_cents = before - session.status().money_cents;

    // It stands seven metres ahead of whoever asked, or as near as there is room.
    session.set(|input| input.forward = 1.0);
    let mut waited_s = 0.0;
    loop {
        expect(waited_s < WITHIN_S, || {
            "the player never got into the car that was brought".to_owned()
        })?;
        session.run("walking to it", 0.4)?;
        waited_s += 0.4;
        session.set(|input| input.use_presses += 1);
        let now = session.run("trying the door", 0.2)?;
        waited_s += 0.2;
        if now.activity == PlayerActivity::Driving {
            break;
        }
    }
    session.until("driving off in it", WITHIN_S, |m| m.speed_m_s > 5.0)?;
    Ok(FetchReport {
        cost_cents,
        came_after_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_left_behind_is_brought_on_the_null_engine() {
        let report = check_fetch(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.cost_cents, 1_200, "{report:?}");
        assert!(report.came_after_s > 5.0, "{report:?}");
    }
}
