//! The headless check of players with no health left, and of people run down.
//!
//! A player falls too far beside a road. They lie there, an ambulance comes, and they are
//! on their feet at the hospital, for a bill. Another does not wait and is there at once.
//! One with no hospital in the world comes round where they are. Then somebody is run down
//! hard, and lies there until an ambulance has come for them.

use super::knock::hunt_south_of;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Session, expect};
use crate::play::{CordonWatch, HurtWatch, MedicsWatch, Refuge};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// How far above the ground the player starts, in metres.
const DROP_FROM_M: f64 = 40.0;
/// Where the made-up hospital is, in metres east and north of the start.
const HOSPITAL_AT_M: (f64, f64) = (20.0, 100.0);
/// Where a player lies beside a road and where in the middle of one, in the same way.
const BESIDE_ROAD_AT_M: (f64, f64) = (20.0, 50.0);
const IN_ROAD_AT_M: (f64, f64) = (-20.0, 62.0);
/// How many lengths of tape are put up round them there at the least.
const LENGTHS_LEAST: usize = 5;
/// How long an ambulance and its crew are given, in seconds.
const COMES_WITHIN_S: f64 = 150.0;
/// How long the player waits for one here, in seconds.
const WAITS_S: f64 = 200.0;
/// What the player has, in cents.
const MONEY_CENTS: i64 = 25_000;

/// What the check of the badly hurt measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HurtReport {
    /// How long the player lay there until they were at the hospital, in seconds.
    pub lay_s: f64,
    /// What the hospital charged, in cents.
    pub bill_cents: i64,
    /// How long whoever was run down lay there, in seconds.
    pub run_down_lay_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has a player fall from too high beside a road.
fn falls(physics: Box<dyn PhysicsPort>, has_hospital: bool) -> Result<Session, String> {
    falls_at(physics, has_hospital, BESIDE_ROAD_AT_M)
}

/// The same so many metres east and north of the start.
fn falls_at(
    physics: Box<dyn PhysicsPort>,
    has_hospital: bool,
    (east_m, north_m): (f64, f64),
) -> Result<Session, String> {
    let coast = Coast::with_crossroads()?;
    let hospital = Refuge {
        name: "the made-up hospital".to_owned(),
        place: coast.place(HOSPITAL_AT_M.0, HOSPITAL_AT_M.1),
        heading_rad: 1.0,
    };
    let start = coast.place(east_m, north_m);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.aloft_m = Some(DROP_FROM_M);
        config.hospitals = has_hospital.then_some(hospital).into_iter().collect();
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            (
                "emergency.player_waits_s",
                if has_hospital { WAITS_S } else { 5.0 },
            ),
            ("time.fixed_hour", 17.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("being badly hurt", 30.0, |m| {
        m.activity == PlayerActivity::Down && m.health <= 0.0
    })?;
    Ok(session)
}

/// What came of players in worlds where one can die.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeathReport {
    /// What somebody the player goes on as had in their pocket, in cents.
    pub pocket_cents: i64,
    /// How far from where the player died they go on, in metres.
    pub goes_on_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has a player who has things and is badly hurt die by the rule `death` of the emergencies.
fn dies(physics: Box<dyn PhysicsPort>, death: f64, waits_s: f64) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_crossroads()?, |config| {
        config.load = Some(SaveGame {
            latitude_rad: config.start.latitude_rad,
            longitude_rad: config.start.longitude_rad,
            health: 0.0,
            money_cents: MONEY_CENTS,
            belongings: vec![("camera".to_owned(), 1)],
            state: config.state.clone(),
            life: 7,
            ..SaveGame::default()
        });
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            ("emergency.death", death),
            ("emergency.player_waits_s", waits_s),
            // Nobody can come.
            ("emergency.enabled", 0.0),
            ("time.fixed_hour", 17.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("being badly hurt", 10.0, |m| {
        m.activity == PlayerActivity::Down && m.health <= 0.0
    })?;
    Ok(session)
}

/// Has a player die on `physics` in a world where they go on as somebody else and in one where
/// that is for good, and reports how they went on, or says what went wrong.
pub fn check_death(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DeathReport, String> {
    let mut session = dies(physics(), 1.0, 4.0)?;
    let lay = session.run("lying there", 1.0)?;
    let told = session.status().prompt;
    expect(told.contains("as somebody else"), || {
        format!("whoever can die is told {told:?}")
    })?;
    let on = session.until("going on as somebody else", 12.0, |m| {
        m.activity == PlayerActivity::OnFoot && m.health > 0.99
    })?;
    session.run("walking on", 0.5)?;
    let status = session.status();
    let goes_on_m = on.distance_m(&lay);
    let watch: HurtWatch = resource(&session);
    expect(
        watch.as_somebody == 1
            && watch.to_hospital == 0
            && status.somebody != 0
            && status.prompt.contains("You go on as")
            && status.money_cents < MONEY_CENTS,
        || format!("{goes_on_m:.0} m on, {watch:?}: {status:?}"),
    )?;
    let save: SaveGame = resource(&session);
    expect(
        save.belongings.is_empty() && save.bearing.somebody == status.somebody && save.life == 7,
        || format!("somebody else has what the dead had: {save:?}"),
    )?;
    let pocket_cents = status.money_cents;
    let mut frames = session.frames;
    drop(session);

    let mut session = dies(physics(), 2.0, 30.0)?;
    session.run("lying there", 0.5)?;
    session.set(|input| input.use_presses += 1);
    session.run("letting go", 1.0)?;
    let save: SaveGame = resource(&session);
    let told = session.status().prompt;
    expect(save.bearing.is_over && save.life == 7, || {
        format!("nothing ended: {save:?}")
    })?;
    // Nothing brings them back but the key that begins another life.
    session.set(|input| input.forward = 1.0);
    let lies = session.run("lying on", 35.0)?;
    session.set(|input| input.forward = 0.0);
    expect(
        lies.health <= 0.0 && lies.activity == PlayerActivity::Down,
        || format!("a life that had ended went on: {lies:?}"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("another life", 5.0, |m| {
        m.activity == PlayerActivity::OnFoot && m.health > 0.99
    })?;
    session.run("standing there", 0.5)?;
    let save: SaveGame = resource(&session);
    expect(
        !save.bearing.is_over
            && save.life == 0
            && save.bearing.somebody == 0
            && save.belongings.iter().all(|(item, _)| item != "camera"),
        || format!("told {told:?}, another life began as {save:?}"),
    )?;
    frames += session.frames;
    Ok(DeathReport {
        pocket_cents,
        goes_on_m,
        frames,
    })
}

/// Has a player who is badly hurt in a world where nobody dies choose how they go on: near by,
/// then as somebody else, which is asked twice. Returns how many frames that took, or says what
/// went wrong.
pub fn check_ways_on(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut frames = 0;
    for is_somebody in [false, true] {
        let mut session = falls(physics(), true)?;
        let lay = session.run("lying there", 2.0)?;
        let asked = session.status();
        let line = if is_somebody {
            let line = choice_for(&asked, "as somebody else")?;
            let sure = choose(&mut session, line)?;
            // They think again, and then they are sure.
            let line = choice_for(&sure, "go back")?;
            let asked = choose(&mut session, line)?;
            let line = choice_for(&asked, "as somebody else")?;
            choice_for(&choose(&mut session, line)?, "Yes")?
        } else {
            choice_for(&asked, "Come round near here")?
        };
        choose(&mut session, line)?;
        let on = session.until("going on", 5.0, |m| {
            m.activity == PlayerActivity::OnFoot && m.health > 0.0
        })?;
        session.run("standing there", 0.5)?;
        let (status, watch) = (session.status(), resource::<HurtWatch>(&session));
        expect(
            status.panel.is_empty()
                && watch.to_hospital == 0
                && (status.somebody != 0) == is_somebody
                && (on.health < 0.6) != is_somebody
                && (status.money_cents == MONEY_CENTS) != is_somebody
                && (watch.came_round == 1) != is_somebody,
            || format!("{on:?} from {lay:?}, {watch:?}: {status:?}"),
        )?;
        frames += session.frames;
    }
    Ok(frames)
}

/// Has a player lie badly hurt in the middle of a street on `physics`, and reports how many
/// lengths of tape the crew of the ambulance puts up round them, or says what went wrong.
pub fn check_tape(physics: Box<dyn PhysicsPort>) -> Result<usize, String> {
    let mut session = falls_at(physics, true, IN_ROAD_AT_M)?;
    let (mut lengths, mut lay_s) = (0, 0.0);
    while resource::<HurtWatch>(&session).to_hospital == 0 {
        session.run("waiting for an ambulance", 0.25)?;
        lay_s += 0.25;
        let tape: CordonWatch = resource(&session);
        let medics: MedicsWatch = resource(&session);
        expect(medics.arrived == 1 || tape.closed == 0, || {
            format!("there was tape before anybody was there to put it up: {tape:?}")
        })?;
        lengths = lengths.max(tape.lengths);
        expect(lay_s < COMES_WITHIN_S, || {
            format!("no ambulance had fetched them after {lay_s} s: {medics:?}")
        })?;
    }
    expect(lengths >= LENGTHS_LEAST, || {
        format!("only {lengths} lengths of tape were put up round somebody in the street")
    })?;
    session.run("the crew driving off", 5.0)?;
    let tape: CordonWatch = resource(&session);
    expect(tape.closed == 0 && tape.lengths == 0, || {
        format!("the street was not opened again: {tape:?}")
    })?;
    Ok(lengths)
}

/// Has a player badly hurt three times and somebody run down on `physics`, and reports how
/// they fared, or says what went wrong.
pub fn check_hurt(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HurtReport, String> {
    // Whoever waits is fetched.
    let mut session = falls(physics(), true)?;
    session.set(|input| input.forward = 1.0);
    let lay = session.run("lying there", 3.0)?;
    let told = session.status().prompt;
    expect(told.contains("badly hurt"), || {
        format!("a player with no health left is told {told:?}")
    })?;
    let mut lay_s = 3.0;
    while resource::<HurtWatch>(&session).to_hospital == 0 {
        let at = session.run("waiting for an ambulance", 0.25)?;
        lay_s += 0.25;
        expect(at.distance_m(&lay) < 2.5 || at.health > 0.0, || {
            format!("a player with no health left walked off: {at:?} from {lay:?}")
        })?;
        expect(lay_s < COMES_WITHIN_S, || {
            format!(
                "no ambulance had fetched them after {lay_s} s: {:?}",
                resource::<MedicsWatch>(&session)
            )
        })?;
    }
    session.set(|input| input.forward = 0.0);
    let medics: MedicsWatch = resource(&session);
    expect(medics.arrived == 1 && medics.taken_ill == 0, || {
        format!("they came to the hospital without an ambulance: {medics:?}")
    })?;
    let at = session.until("being on their feet", 5.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let bill_cents = resource::<HurtWatch>(&session).bills_cents;
    let status = session.status();
    let off_m = (at.east_m - HOSPITAL_AT_M.0).hypot(at.north_m - HOSPITAL_AT_M.1);
    expect(
        off_m < 8.0
            && at.health > 0.99
            && status.prompt.contains("The bill is")
            && status.money_cents == MONEY_CENTS - bill_cents
            && status.money_cents >= 0,
        || format!("{off_m:.0} m from the hospital with a bill of {bill_cents}: {status:?}"),
    )?;
    let mut frames = session.frames;
    drop(session);

    // Whoever does not want to wait is there at once.
    let mut session = falls(physics(), true)?;
    session.run("lying there", 1.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("waking in the hospital", 2.0, |m| m.health > 0.99)?;
    frames += session.frames;
    drop(session);

    // With no hospital they come round where they are, sore.
    let mut session = falls(physics(), false)?;
    let round = session.until("coming round", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot && m.health > 0.0
    })?;
    expect(round.health < 0.6, || {
        format!("they came round as if nothing had been: {round:?}")
    })?;
    frames += session.frames;
    drop(session);

    // Somebody is run down.
    let mut session = Session::start(physics(), Coast::with_crossroads()?, |config| {
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            // The check drives slowly.
            ("emergency.hurt_from_m_s", 3.0),
            ("law.enabled", 0.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.run("the town waking", 3.0)?;
    hunt_south_of(&mut session, 90.0, |seen| seen.knocked >= 1)?;
    session.run("the blow landing", 1.0)?;
    let struck: MedicsWatch = resource(&session);
    expect(struck.run_down >= 1 && struck.lies_at.is_some(), || {
        format!(
            "nobody was called for somebody who was run down: {struck:?}, {:?}",
            session.status().prompt
        )
    })?;
    let mut run_down_lay_s = 1.0;
    // The car may have hit more than one.
    while resource::<MedicsWatch>(&session).helped < struck.run_down {
        session.run("an ambulance coming for them", 0.25)?;
        run_down_lay_s += 0.25;
        expect(run_down_lay_s < COMES_WITHIN_S, || {
            format!(
                "nobody had helped them after {run_down_lay_s} s: {:?}",
                resource::<MedicsWatch>(&session)
            )
        })?;
    }
    frames += session.frames;
    Ok(HurtReport {
        lay_s,
        bill_cents,
        run_down_lay_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn the_dead_go_on_as_somebody_else_or_begin_another_life() {
        let report = check_death(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
        assert_eq!(report.pocket_cents, 8_000);
        assert!(report.goes_on_m > 1.0, "{report:?}");
    }

    #[test]
    fn the_badly_hurt_choose_how_they_go_on() {
        let frames = check_ways_on(|| Box::new(NullPhysics::new())).unwrap();
        assert!(frames > 0);
    }

    #[test]
    fn whoever_lies_in_a_street_has_tape_put_round_them() {
        let lengths = check_tape(Box::new(NullPhysics::new())).unwrap();
        assert!(lengths >= LENGTHS_LEAST, "{lengths}");
    }

    #[test]
    fn the_badly_hurt_are_fetched_and_are_well_again() {
        let report = check_hurt(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
        assert!(report.bill_cents > 0, "{report:?}");
        assert!(report.lay_s > 5.0, "{report:?}");
    }
}
