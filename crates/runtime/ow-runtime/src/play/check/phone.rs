//! The headless check of the phone.
//!
//! A player takes it out, reads the weather to come and the tides, and calls a cab.
//! The cab takes them to the other end of the made-up coast for its fare. Someone
//! short of money is not taken. After an earthquake there is no signal for a while.

use super::town::choice_for;
use super::town::choose;
use super::{Coast, Session, expect};
use crate::play::{CabStop, Shake};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, PlayerStatus};

/// Where the made-up cab goes, in metres east and north of the start.
const STOP_M: (f64, f64) = (-250.0, 300.0);
/// Where the car stands, in metres east and north of the start.
pub(super) const CAR_M: (f64, f64) = (3.5, 7.0);
/// What the player has on them, in dollars, and what the ride costs at least, in
/// cents.
const HAS_DOLLARS: f64 = 20.0;
const LEAST_CENTS: i64 = 310;

/// How long phones have no signal after the earthquake in the check, in seconds.
const JAMMED_S: f64 = 3.0;

/// What the check of the phone measured.
#[derive(Debug, Clone, PartialEq)]
pub struct PhoneReport {
    /// What the ride cost, in cents.
    pub fare_cents: i64,
    /// How far from where they asked for the player was set down, in metres.
    pub set_down_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

pub(super) fn start(physics: Box<dyn PhysicsPort>, dollars: f64) -> Result<Session, String> {
    let coast = Coast::new()?;
    let stop = CabStop {
        name: "The far end".to_owned(),
        place: coast.place(STOP_M.0, STOP_M.1),
        heading_rad: 0.0,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.cab_stops = vec![stop];
        let _ = config.rules.set("economy.starting_money", dollars);
        let _ = config.rules.set("ecology.plants", 0.0);
        let _ = config.rules.set("signal.jammed_s", JAMMED_S);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    Ok(session)
}

/// Goes to a page of the phone and back, and returns what was on it.
fn page(session: &mut Session, name: &str) -> Result<PlayerStatus, String> {
    let line = choice_for(&session.status(), name)?;
    let shown = choose(session, line)?;
    choose(session, 9)?;
    Ok(shown)
}

/// Uses a phone on `physics` and reports how it went, or says what went wrong.
pub fn check_phone(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PhoneReport, String> {
    let mut session = start(physics(), HAS_DOLLARS)?;
    let has = |status: &PlayerStatus, words: &str| {
        expect(status.panel.iter().any(|line| line.contains(words)), || {
            format!("the phone does not say {words:?}: {:?}", status.panel)
        })
    };
    has(&page(&mut session, "Weather")?, "Now: ")?;
    let sky = page(&mut session, "tides")?;
    for words in ["Sunrise at ", "Sunset at ", "moon"] {
        has(&sky, words)?;
    }

    let before = session.status().money_cents;
    let line = choice_for(&session.status(), "cab")?;
    let offers = choose(&mut session, line)?;
    let line = choice_for(&offers, "The far end")?;
    choose(&mut session, line)?;
    let there = session.until("the cab taking them there", 40.0, |m| {
        m.activity == PlayerActivity::OnFoot && m.north_m > STOP_M.1 * 0.5
    })?;
    let there = session.run("getting out", 1.0).unwrap_or(there);
    let set_down_m = (there.east_m - STOP_M.0).hypot(there.north_m - STOP_M.1);
    expect(set_down_m < 60.0, || {
        format!("set down {set_down_m:.0} m from the stop")
    })?;
    let fare_cents = before - session.status().money_cents;
    expect(fare_cents > LEAST_CENTS, || {
        format!("the ride cost {fare_cents} cents")
    })?;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out again", 0.3)?;
    has(&page(&mut session, "Messages")?, "A cab to The far end")?;
    let mut frames = session.frames;
    drop(session);

    // With nothing in the pocket there is no ride.
    let mut session = start(physics(), 0.0)?;
    let line = choice_for(&session.status(), "cab")?;
    let offers = choose(&mut session, line)?;
    let line = choice_for(&offers, "The far end")?;
    has(&choose(&mut session, line)?, "You are short")?;
    choose(&mut session, 9)?;

    // After a strong earthquake nobody gets through for a while.
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(Shake { magnitude: 7.0 });
    session.run("the ground shaking", 0.5)?;
    has(&page(&mut session, "Weather")?, "no signal")?;
    has(&page(&mut session, "cab")?, "no signal")?;
    session.run("getting through again", JAMMED_S)?;
    has(&page(&mut session, "Weather")?, "Now: ")?;
    frames += session.frames;
    Ok(PhoneReport {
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
    fn what_somebody_pressed_before_they_came_is_not_answered() {
        let mut session =
            Session::start(Box::new(NullPhysics::new()), Coast::new().unwrap(), |_| {}).unwrap();
        // As a player does who comes from another server.
        session.set(|input| input.phone_presses = 3);
        session.run("coming into the world", 3.0).unwrap();
        assert!(session.status().panel.is_empty(), "{:?}", session.status());
        session.set(|input| input.phone_presses += 1);
        session.run("taking the phone out", 0.3).unwrap();
        assert!(!session.status().panel.is_empty());
    }

    #[test]
    fn a_phone_tells_the_weather_and_calls_a_cab_on_the_null_engine() {
        let report = check_phone(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.fare_cents < 1_000, "{report:?}");
    }
}
