//! The headless check of police cars.
//!
//! A player sits in a car on the made-up roads when the law begins to look for
//! them. A police car must set out from out of sight, come with its siren on,
//! stop beside the player who waits, and hand out the penalty; then it must
//! drive off without its siren. Sought again, the player gets out as it comes:
//! the officer must get out as well and reach them on foot.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{LawWatch, Seek};
use ow_port_physics::PhysicsPort;
use ow_session::{CarFit, PlayerActivity, SaveGame, SavedCar, StandIn};

/// Where the car stands: by the kerb of the wide road, facing east, in metres
/// east and north of the start.
const CAR_AT_M: (f64, f64) = (-20.0, 55.0);
/// Where the player stands, in the same way.
const PLAYER_AT_M: (f64, f64) = (-20.0, 52.0);
/// How long a police car may take to come and stop somebody, in seconds.
const COMES_WITHIN_S: f64 = 120.0;
/// How near it is when the player gets out, in metres.
const GETS_OUT_AT_M: f64 = 60.0;

/// What the check of police cars measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PursuitReport {
    /// How far off the first police car set out, in metres.
    pub set_out_m: f64,
    /// How long it took to come, in seconds.
    pub took_s: f64,
    /// How long the officer on foot took from the second one, in seconds.
    pub on_foot_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// How many figures of a kind there are.
fn count(session: &Session, of: StandIn) -> usize {
    super::medics::count(session, of)
}

/// Starts the player beside a car by the kerb, which stands to the north of them.
pub(super) fn beside_a_car(physics: Box<dyn PhysicsPort>) -> Result<Session, String> {
    let coast = Coast::with_crossroads()?;
    let here = coast.place(PLAYER_AT_M.0, PLAYER_AT_M.1);
    let car = coast.place(CAR_AT_M.0, CAR_AT_M.1);
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        money_cents: 100_000,
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
            height_m: None,
            heading_rad: std::f64::consts::FRAC_PI_2,
            health: 1.0,
            look: None,
            fit: CarFit::default(),
        }),
        ..SaveGame::default()
    };
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("time.fixed_hour", 17.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the roads filling", 3.0)?;
    Ok(session)
}

/// Starts the player beside that car and has them get in.
fn seated(physics: Box<dyn PhysicsPort>) -> Result<Session, String> {
    let mut session = beside_a_car(physics)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 3.0, |m| m.activity == PlayerActivity::Driving)?;
    Ok(session)
}

/// Has the law look for the player, who sits in a car.
fn seek(session: &mut Session) -> Result<LawWatch, String> {
    let before: LawWatch = resource(session);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(Seek);
    session.run("the law taking notice", 1.0)?;
    let watch: LawWatch = resource(session);
    expect(
        watch.cars_sent == before.cars_sent + 1 && watch.cars.len() == 1,
        || format!("no police car set out: {watch:?}"),
    )?;
    Ok(watch)
}

/// Runs until the player is stopped. Returns how long that took, in seconds,
/// and whether a siren was on.
fn until_stopped(session: &mut Session) -> Result<(f64, bool), String> {
    let before: LawWatch = resource(session);
    let (mut waited_s, mut siren) = (0.0, false);
    loop {
        session.run("waiting for the police", 0.25)?;
        waited_s += 0.25;
        siren |= count(session, StandIn::PoliceCarHurrying) > 0;
        let watch: LawWatch = resource(session);
        if watch.stopped > before.stopped {
            return Ok((waited_s, siren));
        }
        expect(waited_s < COMES_WITHIN_S, || {
            format!("nobody came in {waited_s} s: {watch:?}")
        })?;
    }
}

/// Has a player in a car sought on `physics`, twice, and reports how they were
/// stopped, or says what went wrong.
pub fn check_pursuit(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PursuitReport, String> {
    let mut session = seated(physics())?;
    let money = session.status().money_cents;
    seek(&mut session)?;
    let (_, siren) = until_stopped(&mut session)?;
    let first: LawWatch = resource(&session);
    expect(siren, || "no siren was on".to_owned())?;
    expect(
        first.pulled_over == 1 && first.last_set_out_m > 60.0,
        || format!("the player should have been stopped by a car: {first:?}"),
    )?;
    session.run("being told", 0.2)?;
    let status = session.status();
    expect(
        status.money_cents == money - first.penalties_cents && first.penalties_cents > 0,
        || format!("{money} cents became {}: {first:?}", status.money_cents),
    )?;
    session.run("the police driving off", 12.0)?;
    let after: LawWatch = resource(&session);
    expect(
        after.cars.is_empty()
            && count(&session, StandIn::PoliceCarHurrying) == 0
            && count(&session, StandIn::PoliceCarThere) == 0,
        || format!("the police car stayed: {after:?}"),
    )?;

    // Again: the player gets out when they see it.
    seek(&mut session)?;
    let mut waited_s = 0.0;
    loop {
        session.run("a police car coming", 0.25)?;
        waited_s += 0.25;
        let watch: LawWatch = resource(&session);
        let near = session
            .around(&watch.cars)
            .first()
            .is_some_and(|(east, north)| {
                (east - CAR_AT_M.0).hypot(north - CAR_AT_M.1) < GETS_OUT_AT_M
            });
        if near {
            break;
        }
        expect(waited_s < COMES_WITHIN_S, || {
            format!("no police car came near in {waited_s} s: {watch:?}")
        })?;
    }
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    let (on_foot_s, _) = until_stopped(&mut session)?;
    let second: LawWatch = resource(&session);
    expect(second.pulled_over == 1 && second.stopped == 2, || {
        format!("an officer should have come on foot: {second:?}")
    })?;
    Ok(PursuitReport {
        set_out_m: first.last_set_out_m,
        took_s: first.last_arrival_s,
        on_foot_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_police_car_comes_after_a_player_who_drives() {
        let report = check_pursuit(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.took_s > 5.0, "{report:?}");
    }
}
