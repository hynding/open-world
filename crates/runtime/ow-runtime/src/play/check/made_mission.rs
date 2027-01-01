//! The headless checks of missions that players make themselves.
//!
//! One player begins a mission of their own: the sky changes as it says and somebody lends
//! them a rope, which a shop will not have and which goes back at the end, when the sky is as
//! it was. They break it off and begin it at a later scene. The recording of it all plays back
//! to the same world. In a second check one of two friends on a server shares a mission and
//! the other begins it: both are on it, and the sky over everybody stays as it is.

use super::replay::replay;
use super::sharing::{ADA, BO, Two};
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect, lock};
use crate::play::Recording;
use ow_null::NullScript;
use ow_port_net::Delivery;
use ow_port_physics::PhysicsPort;
use ow_scenario::{Effect, Goal, Happening, MissionDraft, Part, Spot};
use ow_session::{ChallengeAsk, ChallengeNews, PlayerActivity, PlayerStatus};
use ow_weather::WeatherKind;

/// Where the mission begins, and where its two people and its bag are, in metres east and
/// north of where the session starts.
const BEGINS_AT_M: (f64, f64) = (-6.0, 26.0);
const VERA_M: (f64, f64) = (-6.0, 32.0);
const BAG_M: (f64, f64) = (-14.0, 40.0);
const TALKS_WITHIN_M: f64 = 1.8;
/// What it pays, in cents, and the hour and the weather it is played in.
const PAID_CENTS: i64 = 2_000;
const HOUR: f64 = 20.0;
const SKY: WeatherKind = WeatherKind::Overcast;
/// How long a walk, an answer of the server and the sky may take, in seconds.
const WALKS_S: f64 = 60.0;
const ANSWER_S: f64 = 6.0;

/// What the check of a mission that its maker plays measured.
#[derive(Debug, Clone, PartialEq)]
pub struct MadeMissionReport {
    /// How long they were on it, in seconds.
    pub seconds: f32,
    /// How many ticks the recording that was played back has.
    pub ticks: usize,
}

/// What the check of one that is shared measured.
#[derive(Debug, Clone, PartialEq)]
pub struct MadeTogetherReport {
    /// What whoever began it was told of what is left out of it.
    pub said: String,
    /// How each of the two was told that it ended.
    pub endings: [Option<String>; 2],
}

fn spot(coast: &Coast, (east_m, north_m): (f64, f64)) -> Spot {
    let at = coast.place(east_m, north_m);
    Spot {
        latitude_deg: at.latitude_deg(),
        longitude_deg: at.longitude_deg(),
        heading_deg: 0.0,
        height_m: None,
    }
}

/// The mission as somebody would make it.
fn bag(coast: &Coast) -> Result<MissionDraft, String> {
    let start = spot(coast, BEGINS_AT_M).start();
    let mut draft = MissionDraft::new("The bag", "Ada", start);
    let vera = draft.add_person("Vera", spot(coast, VERA_M))?;
    let bag = draft.add_thing("the bag", None, spot(coast, BAG_M))?;
    draft.add_scene(Goal::Talk(vera), "")?;
    draft.add_scene(Goal::Take(bag), "")?;
    draft.add_scene(Goal::Talk(vera), "")?;
    draft.set_answer(0, 0, "I will fetch it.");
    draft.add_effect(Part::Answer(0, 0), Effect::Give("rope".to_owned(), 1))?;
    draft.set_answer(2, 0, "Here it is.");
    draft.add_effect(Part::Ending(0), Effect::Pay(PAID_CENTS))?;
    draft.add_effect(Part::Ending(0), Effect::Give("water".to_owned(), 1))?;
    let sky = draft.add_when(Goal::Wait(1.0), "", Effect::Weather(Some(SKY)))?;
    draft.add_effect(Part::When(sky), Effect::Hour(HOUR))?;
    draft.add_when(
        Goal::Wait(2.0),
        "",
        Effect::Happen(Happening::PowerCut(30.0)),
    )?;
    draft.add_when(Goal::Take(bag), "", Effect::Tell("That is it!".to_owned()))?;
    match draft.problem() {
        Some(problem) => Err(problem),
        None => Ok(draft),
    }
}

fn ask(session: &mut Session, ask: &ChallengeAsk) -> Result<(), String> {
    let client = session.simulation.client_mut().ok_or("no client half")?;
    let net = &mut client.ports_mut().net;
    net.broadcast(Delivery::ReliableOrdered, ask.encode())
        .map_err(|error| error.to_string())
}

fn has(
    session: &mut Session,
    what: &str,
    is_so: impl Fn(&PlayerStatus) -> bool,
) -> Result<(), String> {
    for _ in 0..(ANSWER_S * super::RATE_HZ) as u32 {
        if is_so(&session.status()) {
            return Ok(());
        }
        session.step()?;
    }
    let told = session.status();
    Err(format!(
        "{what}: {:?}, {:?}, {:?}, {:?}, {}",
        told.scenario_text, told.prompt, told.panel, told.weather.kind, told.power_on
    ))
}

fn talks(session: &mut Session, answer: &str) -> Result<(), String> {
    walk_to(session, "walking to Vera", VERA_M, TALKS_WITHIN_M, WALKS_S)?;
    has(session, "Vera to talk to", |told| {
        told.prompt == "Press E to talk to Vera"
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("talking to her", 0.3)?;
    let line = choice_for(&session.status(), answer)?;
    choose(session, line)?;
    Ok(())
}

fn fetches(session: &mut Session) -> Result<(), String> {
    walk_to(session, "walking to the bag", BAG_M, 1.0, WALKS_S)?;
    has(session, "the bag being there", |told| {
        told.prompt == "Press E to pick up the bag"
    })?;
    session.set(|input| input.use_presses += 1);
    has(session, "the bag in hand", |told| {
        told.scenario_text.contains("Talk to Vera")
    })?;
    Ok(())
}

/// Has a player go through a mission of their own on `physics`, and plays the recording back.
pub fn check_made_mission(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<MadeMissionReport, String> {
    let coast = Coast::new()?;
    let draft = bag(&coast)?;
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        config.record = true;
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let was = session.status();
    let text = draft.scenario().to_text();
    ask(&mut session, &ChallengeAsk::Begin(text.clone()))?;
    session.until("being taken to the start", ANSWER_S, |m| {
        m.activity == PlayerActivity::OnFoot
            && (m.east_m - BEGINS_AT_M.0).hypot(m.north_m - BEGINS_AT_M.1) < 1.0
    })?;
    has(&mut session, "the sky of the mission", |told| {
        told.scenario_title == "The bag" && told.weather.kind == SKY && !told.power_on
    })?;
    talks(&mut session, "I will fetch it")?;
    fetches(&mut session)?;
    talks(&mut session, "Here it is")?;
    has(&mut session, "the ending", |told| {
        told.scenario_progress >= 1.0
    })?;
    session.run("the sky being as it was", 1.5)?;
    let now = session.status();
    expect(
        now.money_cents == was.money_cents + PAID_CENTS && now.weather.kind == was.weather.kind,
        || {
            format!(
                "it paid {} cents and left the sky as {:?}",
                now.money_cents - was.money_cents,
                now.weather.kind
            )
        },
    )?;

    // Once more from the second scene on, and broken off.
    let later = draft.from_scene(1, spot(&coast, BEGINS_AT_M).start());
    ask(&mut session, &ChallengeAsk::Begin(later.to_text()))?;
    has(&mut session, "the second scene", |told| {
        told.scenario_text.contains("Pick up the bag")
    })?;
    session.run("standing about in it", 1.2)?;
    ask(&mut session, &ChallengeAsk::Leave)?;
    has(&mut session, "being on no mission", |told| {
        told.scenario_title != "The bag"
    })?;
    session.run("standing about", 1.0)?;

    let news = lock(&session.shared).challenge_news.clone();
    let over = news.iter().filter_map(|news| match news {
        ChallengeNews::MissionOver { ending, seconds } => Some((ending.clone(), *seconds)),
        _ => None,
    });
    let over: Vec<(Option<String>, f32)> = over.collect();
    let seconds = match over.as_slice() {
        [(Some(_), seconds), (None, _)] => *seconds,
        _ => return Err(format!("the player was told {news:?}")),
    };
    let recording = (session.simulation.server())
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
    Ok(MadeMissionReport {
        seconds,
        ticks: recording.ticks.len(),
    })
}

fn news(two: &Two, seat: usize) -> Vec<ChallengeNews> {
    lock(&two.table.seats[seat].shared).challenge_news.clone()
}

fn send(two: &mut Two, seat: usize, ask: &ChallengeAsk) {
    // Nobody asks twice in a second.
    two.run(1.2);
    let net = &mut two.table.seats[seat].client.ports_mut().net;
    let _ = net.broadcast(Delivery::ReliableOrdered, ask.encode());
}

/// Has one of two friends on a server share a mission, and the other begin it on `physics`.
pub fn check_made_together(physics: Box<dyn PhysicsPort>) -> Result<MadeTogetherReport, String> {
    let coast = Coast::new()?;
    let draft = bag(&coast)?;
    let mut two = Two::friends(&coast, physics, |_| {})?;
    let was = [ADA, BO].map(|seat| two.status(seat));
    send(
        &mut two,
        ADA,
        &ChallengeAsk::Share(draft.scenario().to_text()),
    );
    two.table.until("Bo being told of it", ANSWER_S, |table| {
        let board = &table.seats[BO].client.session().challenges;
        board
            .first()
            .is_some_and(|row| (row.people, row.endings) == (1, 1))
    })?;
    let number = two.table.seats[BO].client.session().challenges[0].number;
    send(&mut two, BO, &ChallengeAsk::BeginShared(number));
    for seat in [BO, ADA] {
        two.until("both being on it", seat, ANSWER_S, |told| {
            told.scenario_text.contains("Talk to Vera")
        })?;
    }
    two.run(4.0);
    let said = news(&two, BO).into_iter().find_map(|news| match news {
        ChallengeNews::Said(words) => Some(words),
        _ => None,
    });
    let said = said.ok_or("Bo was not told what is left out")?;
    let told = two.status(ADA);
    expect(
        told.power_on && told.weather.kind == was[ADA].weather.kind,
        || "the mission of one changed the sky of all".to_owned(),
    )?;
    two.walk(BO, VERA_M, TALKS_WITHIN_M)?;
    two.uses(BO, "Press E to talk to Vera")?;
    two.says(BO, "I will fetch it")?;
    two.walk(ADA, BAG_M, 1.0)?;
    two.uses(ADA, "Press E to pick up the bag")?;
    two.walk(ADA, VERA_M, TALKS_WITHIN_M)?;
    two.uses(ADA, "Press E to talk to Vera")?;
    two.says(ADA, "Here it is")?;
    two.run(1.0);
    let endings = [ADA, BO].map(|seat| {
        news(&two, seat)
            .into_iter()
            .rev()
            .find_map(|news| match news {
                ChallengeNews::MissionOver { ending, .. } => ending,
                _ => None,
            })
    });
    expect(endings.iter().all(Option::is_some), || {
        format!("the two were told of its end so: {endings:?}")
    })?;
    let now = [ADA, BO].map(|seat| two.status(seat).money_cents);
    expect(now == was.map(|was| was.money_cents), || {
        format!("a mission of a player's paid on a server: {now:?}")
    })?;
    Ok(MadeTogetherReport { said, endings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_plays_a_mission_of_their_own() {
        check_made_mission(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn two_friends_play_a_mission_that_one_of_them_made() {
        let report = check_made_together(Box::new(NullPhysics::new())).unwrap();
        assert!(report.said.contains("without its weather"), "{report:?}");
    }
}
