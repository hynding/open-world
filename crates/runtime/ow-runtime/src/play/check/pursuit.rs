//! The headless check of police cars.
//!
//! A player sits in a car on the made-up roads when the law begins to look for
//! them. A police car must set out from out of sight, come with its siren on,
//! stop beside the player who waits, and hand out the penalty; then it must
//! drive off without its siren. Sought again, the player gets out as it comes:
//! the officer must get out as well and reach them on foot.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{EquipmentWatch, LawWatch, Seek};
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

/// Starts the player beside a car by the kerb, which stands to the north of them, with
/// `more` rules.
pub(super) fn beside_a_car(
    physics: Box<dyn PhysicsPort>,
    more: &[(&str, f64)],
) -> Result<Session, String> {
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
            boot: Vec::new(),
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
            // The player drives along the kerb.
            ("traffic.parked_share", 0.0),
            ("traffic.parks_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
        for (rule, value) in more {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the roads filling", 3.0)?;
    Ok(session)
}

/// Starts the player beside that car and has them get in.
fn seated(physics: Box<dyn PhysicsPort>, more: &[(&str, f64)]) -> Result<Session, String> {
    let mut session = beside_a_car(physics, more)?;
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
    let mut session = seated(physics(), &[])?;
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

/// What the check of police cars on patrol measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatrolReport {
    /// What driving over a red light cost, in cents.
    pub red_light_cents: i64,
    /// What driving too fast cost, in cents.
    pub too_fast_cents: i64,
    /// How long the police car that saw the player over the red light took to stop them, in
    /// seconds.
    pub took_s: f64,
}

/// Drives a player along the wide road, past its lights, for so many seconds or until the
/// police on patrol see something. Returns what the law has done, and how far east of the start
/// that brought them, in metres.
fn drive_past(session: &mut Session, for_s: f64) -> Result<(LawWatch, f64), String> {
    session.set(|input| input.forward = 1.0);
    let mut driven_s = 0.0;
    while driven_s < for_s && resource::<LawWatch>(session).seen_driving == 0 {
        session.run("driving along", 0.25)?;
        driven_s += 0.25;
    }
    session.set(|input| input.forward = -1.0);
    let at_m = session
        .until("stopping", 10.0, |m| m.speed_m_s < 0.5)?
        .east_m;
    session.set(|input| input.forward = 0.0);
    Ok((resource(session), at_m))
}

/// Has a player drive over a red light and too fast on `physics`, with every car on the
/// roads a police car on patrol, and then with none. Fails with a description if the police
/// that see it do not stop them for it, or if anybody comes when none does.
pub fn check_patrol(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PatrolReport, String> {
    let stopped_for = |rules: &[(&str, f64)]| -> Result<(i64, f64), String> {
        let mut session = seated(physics(), rules)?;
        let (seen, at_m) = drive_past(&mut session, 20.0)?;
        expect(seen.seen_driving == 1 && seen.searches == 1, || {
            let cars = session.traffic();
            format!("nobody on patrol minded it by {at_m:.0} m east, with {cars:.0?}: {seen:?}")
        })?;
        until_stopped(&mut session)?;
        let after: LawWatch = resource(&session);
        expect(after.stopped == 1 && after.cars_sent == 0, || {
            format!("whoever saw it should have come: {after:?}")
        })?;
        Ok((after.penalties_cents, after.last_arrival_s))
    };
    // Every light is red but for a moment.
    let (red, everybody) = (("traffic.all_red_s", 1_000.0), ("law.patrol_share", 1.0));
    let (red_light_cents, took_s) = stopped_for(&[red, everybody, ("law.too_fast_times", 0.0)])?;
    let (too_fast_cents, _) = stopped_for(&[everybody, ("law.too_fast_times", 0.4)])?;
    expect(red_light_cents > too_fast_cents, || {
        format!("{red_light_cents} cents for a red light and {too_fast_cents} for driving too fast")
    })?;
    let nobody = ("law.patrol_share", 0.0);
    let mut session = seated(physics(), &[red, nobody, ("law.too_fast_times", 0.4)])?;
    let (watch, _) = drive_past(&mut session, 12.0)?;
    expect(watch.seen_driving == 0 && watch.searches == 0, || {
        format!("nobody was there to see it: {watch:?}")
    })?;
    Ok(PatrolReport {
        red_light_cents,
        too_fast_cents,
        took_s,
    })
}

/// What the check of road blocks measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockReport {
    /// How many police cars stood across the road.
    pub cars: usize,
    /// How far ahead of the player that was when they were put there, in metres.
    pub ahead_m: f64,
    /// How far past the middle of them the player came in the car, in metres; less than 0
    /// when they were kept from it.
    pub past_m: f64,
    /// How fast the player went as the spikes let the tyres down, in metres per second.
    pub at_m_s: f64,
}

/// Has a player drive on with the police after them on `physics` until the road ahead is
/// closed, and drive on into that. Fails with a description if no road is closed, if the
/// spikes before the cars do nothing, or if the road stays closed once the player was
/// stopped.
pub fn check_block(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BlockReport, String> {
    let rules = [
        ("traffic.density", 0.0),
        ("law.block_from", 1.0),
        ("law.block_after_s", 0.5),
        ("law.block_every_s", 1_000.0),
        ("law.block_ahead_m", 90.0),
        ("law.too_fast_times", 0.0),
    ];
    let mut session = seated(physics(), &rules)?;
    seek(&mut session)?;
    session.set(|input| input.forward = 0.7);
    let mut driven_s = 0.0;
    while resource::<LawWatch>(&session).blocks == 0 {
        expect(driven_s < 6.0, || "no road was closed".to_owned())?;
        session.run("driving on", 0.25)?;
        driven_s += 0.25;
    }
    let watch: LawWatch = resource(&session);
    let block = watch.last_block.ok_or("the road block is nowhere")?;
    let across_m = session.around(&[block]).first().map_or(0.0, |at| at.0);
    let mut at_m = session.run("seeing it", 0.1)?.east_m;
    let (cars, ahead_m) = (watch.blocking, across_m - at_m);
    expect(cars == 4 && ahead_m > 60.0, || {
        format!("{cars} cars stand across the road {ahead_m:.0} m ahead")
    })?;
    let (mut at_m_s, mut furthest_m) = (0.0, f64::MIN);
    for _ in 0..60 {
        at_m = session.run("driving into it", 0.25)?.east_m;
        furthest_m = furthest_m.max(at_m - across_m);
        let let_down = resource::<EquipmentWatch>(&session).tyres_let_down;
        if at_m_s == 0.0 && let_down > 0 {
            at_m_s = f64::from(session.status().speed_m_s);
            session.set(|input| input.forward = 0.0);
        }
    }
    expect(at_m_s > 0.0, || {
        format!("no tyre was let down; the car came to {furthest_m:.1} m past the cars")
    })?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping", 20.0, |m| m.speed_m_s < 0.5)?;
    session.set(|input| input.forward = 0.0);
    until_stopped(&mut session)?;
    session.run("the road being opened again", 40.0)?;
    let after: LawWatch = resource(&session);
    expect(after.blocking == 0 && after.blocks == 1, || {
        format!("the road is still closed: {after:?}")
    })?;
    Ok(BlockReport {
        cars,
        ahead_m,
        past_m: furthest_m,
        at_m_s,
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

    #[test]
    fn the_police_close_the_road_ahead_of_who_drives_on() {
        let report = check_block(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.at_m_s > 3.0, "{report:?}");
    }

    #[test]
    fn police_on_patrol_stop_who_drives_over_a_red_light_or_too_fast() {
        let report = check_patrol(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.red_light_cents, 25_000, "{report:?}");
        assert_eq!(report.too_fast_cents, 20_000, "{report:?}");
    }
}
