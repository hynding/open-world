//! The headless check of the phone.
//!
//! A player takes it out, reads the weather to come and the tides, and calls a cab.
//! The cab takes them to the other end of the made-up coast for its fare. Someone
//! short of money is not taken. Bad weather is told of before anybody asks, and the camera
//! is on the phone's last line, which puts the list away. After an earthquake there is no signal for a while.

use super::town::choice_for;
use super::town::choose;
use super::{Coast, Session, expect};
use crate::play::{CabStop, Shake};
use ow_port_physics::PhysicsPort;
#[cfg(test)]
use ow_session::SaveGame;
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

/// How a warning of the weather begins.
const WARNING: &str = "Weather warning: ";

/// How many other places a cab goes to are nearer, which is more than one page of them.
const NEARER_STOPS: u32 = 9;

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
    // More than are on one page are nearer.
    let nearer: Vec<CabStop> = (1..=NEARER_STOPS)
        .map(|number| CabStop {
            name: format!("Stop {number}"),
            place: coast.place(STOP_M.0, STOP_M.1 * 0.5 + f64::from(number)),
            heading_rad: 0.0,
        })
        .collect();
    let mut session = Session::start(physics, coast, |config| {
        config.cab_stops = nearer.into_iter().chain([stop]).collect();
        let _ = config.rules.set("economy.starting_money", dollars);
        let _ = config.rules.set("ecology.plants", 0.0);
        let _ = config.rules.set("signal.jammed_s", JAMMED_S);
        // The lines hold, and only the masts are jammed.
        let _ = config.rules.set("utilities.quake_m_s", 100.0);
        let _ = config.rules.set("utilities.quake_certain_m_s", 200.0);
        // A breath of wind is a danger to whoever set the rules so.
        let _ = config.rules.set("warnings.gust_m_s", 1.0);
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
    let weather = page(&mut session, "1 Weather")?;
    for words in ["Now: ", "The sea is ", "The air is "] {
        has(&weather, words)?;
    }
    let sky = page(&mut session, "tides")?;
    for words in ["Sunrise at ", "Sunset at ", "moon"] {
        has(&sky, words)?;
    }

    let before = session.status().money_cents;
    let line = choice_for(&session.status(), "cab")?;
    let offers = choose(&mut session, line)?;
    let line = choice_for(&offers, "Farther places")?;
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
    let line = choice_for(&offers, "Farther places")?;
    let offers = choose(&mut session, line)?;
    let line = choice_for(&offers, "The far end")?;
    has(&choose(&mut session, line)?, "You are short")?;
    choose(&mut session, 9)?;

    let told = session.status();
    has(&told, WARNING)?;
    has(&told, "strong wind")?;
    has(&page(&mut session, "1 Weather")?, WARNING)?;
    // Whoever has met nobody yet knows nobody.
    let line = choice_for(&session.status(), "Messages")?;
    let shown = choose(&mut session, line)?;
    let line = choice_for(&shown, "People I know")?;
    has(&choose(&mut session, line)?, "Nobody yet")?;
    while session
        .status()
        .panel
        .iter()
        .all(|line| !line.contains("Camera"))
    {
        choose(&mut session, 9)?;
    }
    let camera = choice_for(&session.status(), "Camera")?;
    let held = choose(&mut session, camera)?;
    expect(held.panel.is_empty(), || {
        format!("the list stays before the camera: {:?}", held.panel)
    })?;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out after a picture", 0.3)?;

    // After a strong earthquake nobody gets through for a while.
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(Shake { magnitude: 7.0 });
    session.run("the ground shaking", 0.5)?;
    has(&page(&mut session, "1 Weather")?, "no signal")?;
    has(&page(&mut session, "cab")?, "no signal")?;
    session.run("getting through again", JAMMED_S)?;
    has(&page(&mut session, "1 Weather")?, "Now: ")?;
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
    fn a_phone_lists_the_people_somebody_knows() {
        let coast = Coast::with_town().unwrap();
        let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
            config.load = Some(SaveGame {
                latitude_rad: config.start.latitude_rad,
                longitude_rad: config.start.longitude_rad,
                health: 1.0,
                // A friend, somebody who knows them, and somebody who is wary of them.
                regard: vec![(11, 0.9), (12, 0.1), (13, -0.9)],
                state: config.state.clone(),
                ..SaveGame::default()
            });
        })
        .unwrap();
        session.run("coming into the world", 3.0).unwrap();
        session.set(|input| input.phone_presses += 1);
        session.run("taking the phone out", 0.3).unwrap();
        for words in ["Messages", "People I know"] {
            let line = choice_for(&session.status(), words).unwrap();
            choose(&mut session, line).unwrap();
        }
        let shown = session.status();
        let friend = choice_for(&shown, ", a friend").unwrap();
        let known = choice_for(&shown, ", knows you").unwrap();
        let wary = choice_for(&shown, ", wary of you").unwrap();
        assert!(friend < known && known < wary, "{:?}", shown.panel);
        let says = |panel: &[String], words: &str| panel.iter().any(|line| line.contains(words));
        let told = choose(&mut session, wary).unwrap();
        assert!(says(&told.panel, "does not want to talk"), "{told:?}");
        let told = choose(&mut session, friend).unwrap();
        assert!(
            says(&told.panel, "I am about") || says(&told.panel, "I am not near you"),
            "{told:?}"
        );
    }

    #[test]
    fn a_phone_tells_the_weather_and_calls_a_cab_on_the_null_engine() {
        let report = check_phone(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.fare_cents < 1_000, "{report:?}");
    }
}
