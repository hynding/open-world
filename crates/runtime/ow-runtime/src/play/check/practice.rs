//! The headless check of the place to practise in.
//!
//! Somebody who is hurt and has things and money asks to be taken there. They are well, have
//! only what they are lent and cannot sell or put that down. They ride what stands there until
//! they are out of reach: they are back at the start and what they rode is out again where it
//! was. What is saved meanwhile is what is theirs. As they leave they are where they were, as
//! they were, with everything that was theirs.

use super::chosen::{ask, bikes};
use super::equipment::from_bag;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;
use ow_session::{ChallengeAsk, PlayerActivity, SaveGame};

/// Where the place is, and where a bicycle stands there, in metres east and north of where the
/// session starts.
const PRACTISE_AT_M: (f64, f64) = (-6.0, 26.0);
const BIKE_AT_M: (f64, f64) = (-6.0, 34.0);
/// How far it reaches, in metres.
const REACH_M: f64 = 60.0;
/// What the player has before, in cents, and how well they are, as a share.
const MONEY_CENTS: i64 = 12_300;
const HEALTH: f64 = 0.5;

/// What the check of the place to practise in measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PracticeReport {
    /// How far from where they were before the player was after leaving, in metres.
    pub back_within_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// The place, as a world would give it.
fn place(coast: &Coast) -> Result<Scenario, String> {
    let degrees = |(east_m, north_m): (f64, f64)| {
        let at = coast.place(east_m, north_m);
        format!(
            "{:.7} {:.7} 0",
            at.latitude_rad.to_degrees(),
            at.longitude_rad.to_degrees()
        )
    };
    let text = format!(
        "scenario try-it-out\ntitle The practice field\nstart {}\npractice {REACH_M}\n\
         lend torch 1\nlend first-aid-kit 2\nplace bicycle {}\n\
         step tasks 1 | Try what you like. Nothing here counts.\n\
         task ride bicycle 20 | Ride the bicycle about.\n",
        degrees(PRACTISE_AT_M),
        degrees(BIKE_AT_M)
    );
    Scenario::parse(&text).map_err(|error| error.to_string())
}

/// Has a player practise on `physics` and leave, and reports how they came out of it, or says
/// what went wrong.
pub fn check_practice(physics: Box<dyn PhysicsPort>) -> Result<PracticeReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let coast = Coast::new()?;
    let practice = place(&coast)?;
    let text = practice.to_text();
    let mut session = Session::start(physics, coast, |config| {
        config.practice = Some(practice);
        config.load = Some(SaveGame {
            latitude_rad: config.start.latitude_rad,
            longitude_rad: config.start.longitude_rad,
            health: HEALTH as f32,
            money_cents: MONEY_CENTS,
            belongings: vec![("coffee".to_owned(), 1)],
            state: config.state.clone(),
            ..SaveGame::default()
        });
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("character.heal_per_s", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let was = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let bikes_before = bikes(&session);

    // What is not the place of this world is none to practise in.
    ask(
        &mut session,
        &ChallengeAsk::Begin(text.replace("first-aid-kit 2", "first-aid-kit 9")),
    )?;
    session.run("another place being refused", 1.2)?;
    expect(session.status().attempt.is_none(), || {
        "a player made a place to practise in of their own".to_owned()
    })?;

    ask(&mut session, &ChallengeAsk::Begin(text))?;
    let is_there = |m: &super::Moment| {
        m.activity == OnFoot
            && (m.east_m - PRACTISE_AT_M.0).hypot(m.north_m - PRACTISE_AT_M.1) < 1.5
    };
    let there = session.until("being taken there", 5.0, is_there)?;
    session.run("the bicycle being put out", 0.8)?;
    let status = session.status();
    expect(
        there.health > 0.99
            && status.money_cents == 0
            && status.scenario_title == "The practice field"
            && status.attempt.as_ref().is_some_and(|it| it.chosen),
        || format!("whoever practises is not fresh: {there:?}, {status:?}"),
    )?;
    expect(bikes(&session) == bikes_before + 1, || {
        format!("{} bicycles were put out", bikes(&session) - bikes_before)
    })?;
    let told = from_bag(&mut session, "First aid kit", true)?;
    expect(told.panel.iter().any(|line| line.contains("lent")), || {
        format!("what is lent was put down: {:?}", told.panel)
    })?;

    // A ride until it goes no farther.
    walk_to(&mut session, "going to the bicycle", BIKE_AT_M, 1.2, 30.0)?;
    session.run("standing by it", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == Riding)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    session.until("being put back at the start", 40.0, is_there)?;
    session.set(|input| input.forward = 0.0);
    session.run("the bicycle being put out anew", 2.0)?;
    let told = session.status();
    expect(told.prompt.contains("as far as you can practise"), || {
        format!("whoever went too far is told {:?}", told.prompt)
    })?;
    expect(bikes(&session) == bikes_before + 1, || {
        format!(
            "there are {} bicycles after it was left far off",
            bikes(&session) - bikes_before
        )
    })?;
    walk_to(&mut session, "going to it again", BIKE_AT_M, 1.2, 30.0)?;
    session.run("standing by it again", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on again", 3.0, |m| m.activity == Riding)?;

    let owns = |save: &SaveGame| {
        save.money_cents == MONEY_CENTS
            && save.belongings == [("coffee".to_owned(), 1)]
            && (f64::from(save.health) - HEALTH).abs() < 0.1
    };
    session.run("a save being made", 1.5)?;
    let save: SaveGame = resource(&session);
    expect(owns(&save), || {
        format!("what was kept while they practised is not theirs: {save:?}")
    })?;

    ask(&mut session, &ChallengeAsk::Leave)?;
    let back = session.until("being back where they were", 10.0, |m| {
        m.activity == OnFoot && m.distance_m(&was) < 3.0
    })?;
    session.run("what stood there going", 1.5)?;
    let save: SaveGame = resource(&session);
    let status = session.status();
    expect(
        owns(&save)
            && status.attempt.is_none()
            && status.money_cents == MONEY_CENTS
            && (back.health - HEALTH).abs() < 0.1,
        || format!("they did not get back what was theirs: {back:?}, {status:?}, {save:?}"),
    )?;
    expect(bikes(&session) == bikes_before, || {
        "the bicycle is still there".to_owned()
    })?;
    Ok(PracticeReport {
        back_within_m: back.distance_m(&was),
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn nothing_counts_where_a_player_practises() {
        let report = check_practice(Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
    }
}
