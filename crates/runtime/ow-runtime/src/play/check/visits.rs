//! The headless check of other people's homes.
//!
//! A player rings at the house on the made-up street and is let in by one of the two who live
//! there, while the other sleeps on. They have something to drink, stay longer than they may, are
//! asked to go, do not, and the police are called. In a second session nobody is at home: nobody
//! answers, the player breaks the door open, goes in and takes what is in a drawer, and nobody
//! ever knows. In a third the people are in: they call the police and run out. In a last one
//! homes have no bells.

use super::fixtures::step_to;
use super::home::{at_the_door_as, out_from_door, walk_in};
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{HouseWatch, LawWatch, VisitWatch, VisitedHome};
use ow_port_physics::PhysicsPort;

/// How long somebody who rings waits, in seconds.
const WAITS_S: f64 = 3.5;
/// How many times a player may have to throw themselves against a door.
const MOST_SHOVES: u32 = 12;
/// How near a drawer the player goes, in metres.
const BY_DRAWER_M: f64 = 0.55;

/// What the check of visits to people's homes measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisitsReport {
    /// How many people were at home when the player was let in.
    pub at_home: usize,
    /// How far over the ground the floor lies where the guest stood, in metres.
    pub floor_over_ground_m: f64,
    /// How many shoves the door took.
    pub shoves: u32,
    /// What was in the drawer, in cents.
    pub taken_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> VisitWatch {
    resource(session)
}

/// Starts a session at the door of the house, at night, with these rules.
fn begin(physics: Box<dyn PhysicsPort>, more: &[(&str, f64)]) -> Result<Session, String> {
    let (session, _) = at_the_door_as(physics, Coast::with_town()?, None, true, |config| {
        // Nobody about in the street to be talked to instead or to see anything, no alarm, and
        // everybody at home with a night's sleep before them, who let people in all the same.
        for (rule, value) in [
            ("time.fixed_hour", 3.5),
            ("bells.house_share", 0.0),
            ("daily.homes", 0.0),
            ("visits.in_by_night", 1.0),
            ("visits.couple_share", 1.0),
            ("visits.lets_in_above", 0.0),
            ("visits.late_from_hour", 4.0),
            ("visits.early_until_hour", 3.0),
        ]
        .iter()
        .chain(more)
        {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    Ok(session)
}

/// Opens the list at the door.
fn look_over(session: &mut Session) -> Result<(), String> {
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2)?;
    Ok(())
}

fn the_home(session: &Session) -> Result<VisitedHome, String> {
    let homes = watch(session).homes;
    let home = homes.first().cloned();
    home.ok_or_else(|| format!("no home stands open: {:?}", watch(session)))
}

/// Rings, and is let in and goes in. Returns how far the floor is over the ground.
fn is_let_in(session: &mut Session) -> Result<f64, String> {
    look_over(session)?;
    let line = choice_for(&session.status(), "Ring the bell")?;
    let rung = choose(session, line)?;
    expect(
        rung.panel.iter().any(|line| line == "You ring the bell."),
        || format!("the bell does not ring: {:?}", rung.panel),
    )?;
    session.run("somebody coming to the door", WAITS_S)?;
    expect(watch(session).let_in == 1, || {
        format!(
            "nobody opened: {:?}, {:?}",
            watch(session),
            session.status()
        )
    })?;
    walk_in(session)
}

/// Breaks the door open. Returns how many shoves it took.
fn breaks_in(session: &mut Session) -> Result<u32, String> {
    for shove in 1..=MOST_SHOVES {
        if session.status().panel.is_empty() {
            look_over(session)?;
        }
        let line = choice_for(&session.status(), "Break the door open")?;
        choose(session, line)?;
        if watch(session).broken == 1 {
            return Ok(shove);
        }
        session.run("getting their breath back", 1.0)?;
        if watch(session).broken == 1 {
            return Ok(shove);
        }
    }
    Err(format!("the door held: {:?}", session.status()))
}

/// Goes in to be the guest of somebody and stays too long.
fn is_a_guest(physics: Box<dyn PhysicsPort>) -> Result<(usize, f64, u32), String> {
    let mut session = begin(
        physics,
        &[
            ("visits.stays_s", 14.0),
            ("visits.goes_within_s", 4.0),
            ("visits.calls_in_s", 2.0),
            // They stand up to whoever will not go, and so are there to be seen.
            ("visits.stands_above", 0.0),
        ],
    )?;
    let floor_m = is_let_in(&mut session)?;
    let home = the_home(&session)?;
    let asleep = home.people.iter().filter(|(.., sleeps)| *sleeps).count();
    expect(home.people.len() == 2 && asleep == 1, || {
        format!("not one of two came to the door: {:?}", home.people)
    })?;
    for (_, at, _) in &home.people {
        let off_m = at.height_m - home.door.height_m;
        expect((-0.05..4.5).contains(&off_m), || {
            format!("somebody at home stands {off_m:.2} m over their floor")
        })?;
    }
    // Whoever let them in has something for them.
    let host = home.people.iter().find(|(.., sleeps)| !sleeps);
    let (_, at, _) = host.ok_or("nobody is up")?;
    let local = session.frame.to_local(at.to_ecef());
    walk_to(
        &mut session,
        "walking up to the host",
        (local.x, -local.z),
        1.2,
        8.0,
    )?;
    let prompt = session.status().prompt;
    expect(prompt.starts_with("Press E to talk to"), || {
        format!("nobody to talk to: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("speaking to them", 0.2)?;
    let line = choice_for(&session.status(), "something to drink")?;
    let given = choose(&mut session, line)?;
    expect(
        given
            .panel
            .iter()
            .any(|line| line.contains("Here you are.")),
        || format!("nothing to drink: {:?}", given.panel),
    )?;
    choose(&mut session, 0)?;
    session.run("staying", 16.0)?;
    let asked = watch(&session);
    expect(asked.asked_to_go == 1, || {
        format!("nobody asked them to go: {asked:?}")
    })?;
    session.run("staying all the same", 9.0)?;
    let law: LawWatch = resource(&session);
    let called = watch(&session).called;
    expect(called == 1 && law.searches >= 1, || {
        format!("called {called} times: {law:?}")
    })?;
    Ok((home.people.len(), floor_m, session.frames))
}

/// Breaks into a house with nobody in. Returns how many shoves it took and what there was.
fn is_a_burglar(physics: Box<dyn PhysicsPort>) -> Result<(u32, i64, u32), String> {
    let mut session = begin(
        physics,
        &[
            ("visits.in_by_night", 0.0),
            // Whoever comes by in the street is too far off to see it.
            ("law.witness_m", 0.0),
            ("visits.money_share", 1.0),
            ("visits.thing_share", 0.0),
        ],
    )?;
    look_over(&mut session)?;
    let line = choice_for(&session.status(), "Ring the bell")?;
    choose(&mut session, line)?;
    session.run("nobody coming to the door", WAITS_S)?;
    let status = session.status();
    expect(
        watch(&session).unanswered == 1
            && status.panel.iter().any(|line| line == "Nobody answers."),
        || format!("{:?}, {:?}", watch(&session), status.panel),
    )?;
    let shoves = breaks_in(&mut session)?;
    walk_in(&mut session)?;
    let home = the_home(&session)?;
    expect(home.people.is_empty(), || {
        format!("somebody is at home: {:?}", home.people)
    })?;
    let before = session.status().money_cents;
    let here = session.before;
    let mut taken_cents = 0;
    let mut drawers: Vec<(f64, (f64, f64))> = home
        .drawers
        .iter()
        .map(|at| session.frame.to_local(at.to_ecef()))
        .map(|local| (local.y, (local.x, -local.z)))
        .collect();
    let floor_m = session.frame.to_local(home.door.to_ecef()).y;
    drawers.retain(|(up_m, _)| (up_m - floor_m).abs() < 1.0);
    for (_, to) in &drawers {
        // One behind the furniture is not walked to.
        if step_to(&mut session, "walking to a drawer", *to, BY_DRAWER_M, 6.0).is_err() {
            continue;
        }
        // What they were told last is shown for a while.
        session.run("standing by it", 6.0)?;
        let prompt = session.status().prompt;
        expect(prompt.starts_with("Press E to look through the"), || {
            let status = session.status();
            format!(
                "{prompt:?} by a drawer at {to:?}, {:?}: {status:?}",
                session.before
            )
        })?;
        session.set(|input| input.use_presses += 1);
        session.run("looking through it", 7.0)?;
        taken_cents = session.status().money_cents - before;
        let again = session.status().prompt;
        expect(!again.starts_with("Press E to look through the"), || {
            "a drawer is full again at once".to_owned()
        })?;
        break;
    }
    expect(taken_cents > 0, || {
        format!("nothing was taken from {drawers:?}, from {here:?}")
    })?;
    session.run("nobody knowing", 10.0)?;
    let law: LawWatch = resource(&session);
    expect(law.searches == 0 && watch(&session).called == 0, || {
        format!("somebody knows: {law:?}, {:?}", watch(&session))
    })?;
    // The door is shut again once nobody is near.
    let mut out_m = vec![0.0, 1.6];
    out_m.push(45.0);
    for out_m in out_m {
        let to = out_from_door(&session, out_m)?;
        walk_to(&mut session, "walking away", to, 0.6, 40.0)?;
    }
    session.run("the door being shut", 3.0)?;
    let open = resource::<HouseWatch>(&session).open;
    expect(open == 0 && watch(&session).homes.is_empty(), || {
        "the home still stands open".to_owned()
    })?;
    Ok((shoves, taken_cents, session.frames))
}

/// Breaks into a house with people in, who run out of it.
fn wakes_people(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut session = begin(
        physics,
        &[
            ("visits.calls_in_s", 3.0),
            // Nobody stands up to anybody.
            ("visits.stands_above", 2.0),
        ],
    )?;
    breaks_in(&mut session)?;
    session.run("the door opening", 2.0)?;
    session.run("people running", 10.0)?;
    let home = the_home(&session)?;
    let law: LawWatch = resource(&session);
    let watched = watch(&session);
    expect(
        watched.called == 1 && law.searches >= 1 && watched.broken == 1,
        || format!("nobody called the police: {watched:?}, {law:?}"),
    )?;
    let floor_m = home.door.height_m;
    let downstairs = home
        .people
        .iter()
        .filter(|(_, at, _)| at.height_m - floor_m < 1.0)
        .count();
    expect(downstairs == 0, || {
        format!("somebody timid is still there: {:?}", home.people)
    })?;
    Ok(session.frames)
}

/// Visits the house on the made-up street on the adapter `physics` makes, by its bell and by
/// force, and reports what came of it, or says what went wrong.
pub fn check_visits(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<VisitsReport, String> {
    let (at_home, floor_over_ground_m, guest) = is_a_guest(physics())?;
    let (shoves, taken_cents, burglar) = is_a_burglar(physics())?;
    let woken = wakes_people(physics())?;
    let mut session = begin(physics(), &[("visits.enabled", 0.0)])?;
    look_over(&mut session)?;
    let status = session.status();
    expect(choice_for(&status, "Ring the bell").is_err(), || {
        format!("a home has a bell all the same: {:?}", status.panel)
    })?;
    Ok(VisitsReport {
        at_home,
        floor_over_ground_m,
        shoves,
        taken_cents,
        frames: guest + burglar + woken + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn homes_are_visited_and_broken_into() {
        let report = check_visits(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.at_home == 2 && report.shoves > 1, "{report:?}");
    }
}
