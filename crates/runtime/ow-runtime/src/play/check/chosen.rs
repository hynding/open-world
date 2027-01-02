//! The headless checks of challenges that players make themselves.
//!
//! One player begins a challenge on a bicycle that is none of the session's, away from where
//! the session starts, wins it, and leaves it on the way: the bicycle goes once they are off
//! it. The recording of all that plays back to the same world. In a second check two players
//! share a server: one shares a challenge, the other finds it, sets its best time and may not
//! take it down.

use super::replay::replay;
use super::together::{Table, table};
use super::traversal::walk_to;
use super::{Coast, Session, expect, lock};
use crate::SharedChallenges;
use crate::play::Recording;
use ow_null::NullScript;
use ow_port_net::Delivery;
use ow_port_physics::PhysicsPort;
use ow_scenario::{Activity, Draft, DraftPlace, PropKind, Start};
use ow_session::{Appearance, ChallengeAsk, ChallengeNews, PlayerActivity, StandIn};

/// Where the challenge begins, its start line and its finish: metres east and north of where
/// the session starts.
const BEGINS_AT_M: (f64, f64) = (-6.0, 26.0);
const START_AT_M: (f64, f64) = (-6.0, 40.0);
const FINISH_AT_M: (f64, f64) = (-6.0, 90.0);
/// How long an answer may take, in seconds.
const ANSWER_S: f64 = 5.0;

/// What the check of a challenge that a player began measured.
#[derive(Debug, Clone, PartialEq)]
pub struct ChosenReport {
    /// How long the player took, in seconds.
    pub seconds: f32,
    /// How many ticks the recording that was played back has.
    pub ticks: usize,
}

/// What the check of a shared challenge measured.
#[derive(Debug, Clone, PartialEq)]
pub struct PassedOnReport {
    /// The time the other player set, in seconds.
    pub best_s: f32,
    /// What everybody was told of it.
    pub said: String,
}

/// The challenge as somebody would lay it out: on a bicycle, or on foot.
fn dash(coast: &Coast, vehicle: Option<PropKind>) -> Result<Draft, String> {
    let degrees = |(east_m, north_m): (f64, f64)| {
        let at = coast.place(east_m, north_m);
        (at.latitude_rad.to_degrees(), at.longitude_rad.to_degrees())
    };
    let (latitude_deg, longitude_deg) = degrees(BEGINS_AT_M);
    let begins = Start {
        latitude_deg,
        longitude_deg,
        heading_deg: 0.0,
        aloft_m: None,
        deck_m: None,
    };
    let mut draft = Draft::new("Dash of my own", "Ada");
    for at_m in [START_AT_M, FINISH_AT_M] {
        let (latitude_deg, longitude_deg) = degrees(at_m);
        let place = DraftPlace {
            latitude_deg,
            longitude_deg,
            heading_deg: 0.0,
            height_m: None,
            activity: Activity::OnFoot,
        };
        draft.add(place, begins, vehicle)?;
    }
    Ok(draft)
}

pub(super) fn ask(session: &mut Session, ask: &ChallengeAsk) -> Result<(), String> {
    let client = session.simulation.client_mut().ok_or("no client half")?;
    client
        .ports_mut()
        .net
        .broadcast(Delivery::ReliableOrdered, ask.encode())
        .map_err(|error| error.to_string())
}

/// How many bicycles and motorcycles there are.
pub(super) fn bikes(session: &Session) -> usize {
    let world = session.simulation.server().map(|server| server.world());
    world.map_or(0, |world| {
        let looks = world.iter::<Appearance>();
        looks
            .filter(|(_, look)| {
                matches!(look, Appearance::Figure { kind: StandIn::Bike, size, .. } if size.z > 1.5)
            })
            .count()
    })
}

/// Has a player begin a challenge of their own on `physics`, win it, and leave it on the way
/// when they try it again; then plays the recording back.
pub fn check_chosen(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ChosenReport, String> {
    let coast = Coast::new()?;
    let mut draft = dash(&coast, Some(PropKind::Bicycle))?;
    draft.tried(60.0);
    let text = draft.scenario()?.to_text();
    let mut session = Session::start(physics(), Coast::new()?, |config| config.record = true)?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let was = session.status();
    let bikes_before = bikes(&session);

    // One that does not read leaves everything as it was.
    ask(
        &mut session,
        &ChallengeAsk::Begin("scenario x\n".to_owned()),
    )?;
    session.run("a challenge being refused", 1.2)?;
    let now = session.status();
    expect(now.attempt.is_none(), || {
        format!("a challenge of nothing was begun: {:?}", now.attempt)
    })?;

    ask(&mut session, &ChallengeAsk::Begin(text.clone()))?;
    session.until("being taken to the start", ANSWER_S, |m| {
        m.activity == PlayerActivity::OnFoot
            && (m.east_m - BEGINS_AT_M.0).hypot(m.north_m - BEGINS_AT_M.1) < 1.0
    })?;
    session.run("the bicycle being put out", 0.5)?;
    let begun = session.status();
    expect(
        begun.scenario_title == "Dash of my own"
            && begun.attempt.as_ref().is_some_and(|attempt| {
                attempt.chosen && attempt.id == "dash-of-my-own" && attempt.clock_s == 0.0
            }),
        || format!("the challenge was not begun: {begun:?}"),
    )?;
    expect(bikes(&session) == bikes_before + 1, || {
        format!("{} bicycles were put out", bikes(&session) - bikes_before)
    })?;

    walk_to(
        &mut session,
        "going to the start line",
        START_AT_M,
        1.2,
        30.0,
    )?;
    session.run("standing by the bicycle", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the bicycle", 3.0, |m| {
        m.activity == PlayerActivity::Riding
    })?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    let mut finish = None;
    for _ in 0..200 {
        session.run("riding to the finish", 0.1)?;
        finish = session.status().attempt.and_then(|attempt| attempt.finish);
        if finish.is_some() {
            break;
        }
    }
    let finish = finish.ok_or("the finish was not reached")?;
    expect(finish.medal.is_some(), || {
        format!("{} seconds earned nothing", finish.seconds)
    })?;

    // From its start again, whatever they are on.
    ask(&mut session, &ChallengeAsk::Begin(text))?;
    session.until("being back at the start", ANSWER_S, |m| {
        m.activity == PlayerActivity::OnFoot && (m.north_m - BEGINS_AT_M.1).abs() < 1.0
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("the bicycle being put out again", 0.6)?;
    expect(bikes(&session) == bikes_before + 1, || {
        "the bicycle of the first try is still there".to_owned()
    })?;
    walk_to(&mut session, "going there again", START_AT_M, 1.2, 30.0)?;
    session.run("standing by the bicycle again", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on again", 3.0, |m| {
        m.activity == PlayerActivity::Riding
    })?;
    ask(&mut session, &ChallengeAsk::Leave)?;
    session.run("leaving the challenge", 0.6)?;
    let left = session.status();
    expect(
        left.scenario_title == was.scenario_title
            && left.attempt.is_none()
            && left.activity == PlayerActivity::Riding
            && bikes(&session) == bikes_before + 1,
        || format!("leaving on the bicycle went wrong: {left:?}"),
    )?;
    session.set(|input| input.use_presses += 1);
    let off = session.until("getting off", 5.0, |m| m.activity == PlayerActivity::OnFoot);
    off.map_err(|why| format!("{why}; the player is told {:?}", session.status().prompt))?;
    session.run("the bicycle going", 0.5)?;
    expect(bikes(&session) == bikes_before, || {
        "the bicycle of a challenge that was left stays about".to_owned()
    })?;
    session.run("standing about", 1.0)?;

    let recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned()
        .ok_or("the session kept no recording")?;
    expect(recording.begins.len() == 3, || {
        format!("{} begins were recorded", recording.begins.len())
    })?;
    let outcome = replay(&recording, &coast, physics(), Box::new(NullScript::new()))?;
    expect(outcome.matched(), || {
        format!("the recording does not play back: {outcome:?}")
    })?;
    Ok(ChosenReport {
        seconds: finish.seconds,
        ticks: recording.ticks.len(),
    })
}

fn send(table: &mut Table, seat: usize, ask: &ChallengeAsk) {
    if let Some(seat) = table.seats.get_mut(seat) {
        let net = &mut seat.client.ports_mut().net;
        let _ = net.broadcast(Delivery::ReliableOrdered, ask.encode());
    }
}

/// The last thing a player was told about challenges.
fn told(table: &Table, seat: usize) -> Option<ChallengeNews> {
    let seat = table.seats.get(seat)?;
    lock(&seat.shared).challenge_news.last().cloned()
}

/// Asks and waits for the words of the answer.
fn answer(table: &mut Table, seat: usize, ask: &ChallengeAsk) -> Result<String, String> {
    // Nobody asks twice in a second.
    table.run(1.2);
    if let Some(seat) = table.seats.get(seat) {
        lock(&seat.shared).challenge_news.clear();
    }
    send(table, seat, ask);
    table.until("an answer", ANSWER_S, |table| told(table, seat).is_some())?;
    match told(table, seat) {
        Some(ChallengeNews::Said(words)) => Ok(words),
        other => Err(format!("{ask:?} was answered {other:?}")),
    }
}

/// Has two players share a server on `physics`: one shares a challenge and the other takes it
/// up.
pub fn check_passed_on(physics: Box<dyn PhysicsPort>) -> Result<PassedOnReport, String> {
    let coast = Coast::new()?;
    let draft = dash(&coast, None)?;
    let text = draft.scenario()?.to_text();
    let mut table = table(physics, |_| {})?;
    table.sit_as("Ada", 11);
    table.sit_as("Bo", 12);
    table.until("both standing in the world", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    let words = answer(&mut table, 0, &ChallengeAsk::Share(text))?;
    expect(words.contains("is shared"), || {
        format!("Ada was told {words:?}")
    })?;
    let board = |table: &Table, seat: usize| {
        let seat = table.seats.get(seat);
        seat.map_or(Vec::new(), |seat| seat.client.session().challenges.clone())
    };
    table.until("both being told of it", ANSWER_S, |table| {
        (0..2).all(|seat| board(table, seat).len() == 1)
    })?;
    let (own, other) = (board(&table, 0), board(&table, 1));
    expect(own[0].own && !other[0].own && other[0].by == "Ada", || {
        format!("Bo is told {other:?}, and Ada {own:?}")
    })?;
    let number = other[0].number;
    let words = answer(&mut table, 1, &ChallengeAsk::TakeDown(number))?;
    expect(words.starts_with("Only whoever"), || {
        format!("Bo was told {words:?} for taking it down")
    })?;

    // Bo runs it; Ada stays where she is and in what the session is about.
    table.run(1.2);
    send(&mut table, 1, &ChallengeAsk::BeginShared(number));
    let at = |table: &Table| {
        let seat = table.seats.get(1)?;
        seat.own(&table.frame)
    };
    table.until("Bo being at the start", ANSWER_S, |table| {
        at(table)
            .is_some_and(|(east, north)| (east - BEGINS_AT_M.0).hypot(north - BEGINS_AT_M.1) < 1.0)
    })?;
    table.run(0.5);
    if let Some(seat) = table.seats.get(1) {
        let mut shared = lock(&seat.shared);
        shared.input.forward = 1.0;
        shared.input.sprint = true;
        shared.input.heading_rad = 0.0;
    }
    table.until("Bo's best time being shown to Ada", 40.0, |table| {
        board(table, 0)
            .first()
            .is_some_and(|row| row.best.is_some())
    })?;
    let best = board(&table, 0)[0].best.clone().unwrap_or_default();
    expect(best.1 == "Bo", || format!("the best time is of {best:?}"))?;
    let ada = lock(&table.seats[0].shared).status.clone();
    expect(ada.is_some_and(|ada| ada.attempt.is_none()), || {
        "Ada was drawn into the challenge".to_owned()
    })?;
    let said = table.seats[0].client.session().chat.last().cloned();
    let said = said.map(|chat| chat.text).unwrap_or_default();
    expect(said.starts_with("Bo has the best time on Dash"), || {
        format!("Ada was told {said:?}")
    })?;

    // Bo keeps a copy, and Ada takes hers down.
    table.run(1.2);
    send(&mut table, 1, &ChallengeAsk::Copy(number));
    table.until(
        "Bo being given the file",
        ANSWER_S,
        |table| matches!(told(table, 1), Some(ChallengeNews::Copy(text)) if text.contains("Dash")),
    )?;
    answer(&mut table, 0, &ChallengeAsk::TakeDown(number))?;
    table.until("nothing being shared", ANSWER_S, |table| {
        (0..2).all(|seat| board(table, seat).is_empty())
    })?;
    let list = table.server.world().resource::<SharedChallenges>();
    expect(list.is_some_and(|list| list.0.is_empty()), || {
        "the server still holds it".to_owned()
    })?;
    Ok(PassedOnReport {
        best_s: best.0,
        said,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_begins_wins_and_leaves_a_challenge_of_their_own() {
        check_chosen(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_shared_challenge_is_found_and_won_by_somebody_else() {
        check_passed_on(Box::new(NullPhysics::new())).unwrap();
    }
}
