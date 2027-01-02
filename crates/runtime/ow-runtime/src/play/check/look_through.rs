//! The headless check of the boots of cars, and of the police who look through what somebody
//! has whom they have stopped.
//!
//! A player who has things that are not theirs puts one into the boot of their car. It is kept
//! there. They push people until an officer stops them, who takes back what was taken, from the
//! bag and from the boot, for a higher penalty. What is theirs they keep.

use super::law::{MOST_PUSHES, push_someone};
use super::phone::CAR_M;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::LawWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// How long the officer is given to arrive, in seconds.
const ARRIVES_WITHIN_S: f64 = 90.0;
/// What the player has, in cents.
const MONEY_CENTS: i64 = 90_000;
/// Close enough to the car to reach its boot, in metres.
const BY_THE_CAR_M: f64 = 2.3;

/// What the check of what the police find measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookThroughReport {
    /// What the player paid, in cents.
    pub penalty_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Turns the open bag on until it says `words`, and returns the line that names `thing` there.
fn turned_to(session: &mut Session, words: &str, thing: &str) -> Result<u8, String> {
    for _ in 0..4 {
        let status = session.status();
        if status.panel.iter().any(|line| line.contains(words)) {
            return choice_for(&status, thing);
        }
        choose(session, 9)?;
    }
    Err(format!(
        "the bag never says {words:?}: {:?}",
        session.status().panel
    ))
}

/// Has a player stow what is not theirs and be stopped on `physics`, and reports what it cost
/// them, or says what went wrong.
pub fn check_look_through(physics: Box<dyn PhysicsPort>) -> Result<LookThroughReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.load = Some(SaveGame {
            latitude_rad: config.start.latitude_rad,
            longitude_rad: config.start.longitude_rad,
            health: 1.0,
            money_cents: MONEY_CENTS,
            belongings: vec![("coffee".to_owned(), 3), ("torch".to_owned(), 1)],
            stolen: vec![("coffee".to_owned(), 2), ("torch".to_owned(), 1)],
            state: config.state.clone(),
            ..SaveGame::default()
        });
        let _ = config.rules.set("traffic.density", 0.0);
        let _ = config.rules.set("traffic.parked_share", 0.0);
        // Nobody wrestles here.
        let _ = config.rules.set("law.holds_s", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town waking", 2.0)?;
    walk_to(&mut session, "going to the car", CAR_M, BY_THE_CAR_M, 30.0)?;
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.2)?;
    let line = turned_to(&mut session, "goes into the boot", "Torch")?;
    let told = choose(&mut session, line)?;
    expect(
        told.panel
            .iter()
            .any(|line| line.contains("In the boot now")),
        || format!("the torch did not go into the boot: {:?}", told.panel),
    )?;
    session.run("a save being made", 1.5)?;
    let save: SaveGame = resource(&session);
    let boot = save.car.as_ref().map(|car| car.boot.clone());
    let boot = boot.unwrap_or_default();
    expect(
        save.belongings == [("coffee".to_owned(), 3)]
            && boot.len() == 1
            && boot.iter().all(|it| it.item == "torch" && it.stolen == 1),
        || format!("what was kept: {:?}, {boot:?}", save.belongings),
    )?;
    // It can be taken out again, and put back.
    let line = turned_to(&mut session, "The boot holds", "Torch")?;
    choose(&mut session, line)?;
    let line = turned_to(&mut session, "goes into the boot", "Torch")?;
    choose(&mut session, line)?;
    session.set(|input| input.bag_presses += 1);
    session.run("closing the bag", 0.2)?;
    // The police know the car by who drove it.
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 4.0, |m| m.activity == Driving)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 4.0, |m| m.activity == OnFoot)?;

    let watched = |session: &Session| session.watched::<LawWatch>();
    for _ in 0..MOST_PUSHES {
        push_someone(&mut session)?;
        session.run("the push being seen", 0.6)?;
        if watched(&session).searches >= 1 {
            break;
        }
    }
    let car_m = (CAR_M.0 - BY_THE_CAR_M, CAR_M.1);
    walk_to(&mut session, "going back to the car", car_m, 2.0, 60.0)?;
    let mut waited_s = 0.0;
    while watched(&session).stopped == 0 {
        session.run("the officer coming", 0.25)?;
        waited_s += 0.25;
        expect(waited_s < ARRIVES_WITHIN_S, || {
            format!("no officer came: {:?}", watched(&session))
        })?;
    }
    session.run("being told", 0.3)?;
    let (law, status) = (watched(&session), session.status());
    expect(
        law.found == 1 && status.prompt.contains("look through your bag and your car"),
        || format!("nothing was found: {law:?}, {:?}", status.prompt),
    )?;
    session.run("another save being made", 1.5)?;
    let save: SaveGame = resource(&session);
    let boot = save.car.as_ref().map_or(0, |car| car.boot.len());
    expect(
        save.belongings == [("coffee".to_owned(), 1)] && boot == 0 && save.stolen.is_empty(),
        || format!("they still have {:?}, {boot} in the boot", save.belongings),
    )?;
    Ok(LookThroughReport {
        penalty_cents: law.penalties_cents,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn what_is_not_theirs_is_taken_back_from_bag_and_boot() {
        let report = check_look_through(Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
        // Three things that were not theirs, beside the pushes.
        assert!(report.penalty_cents > 18_000, "{report:?}");
    }
}
