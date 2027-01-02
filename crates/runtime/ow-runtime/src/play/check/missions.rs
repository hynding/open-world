//! The headless check of missions.
//!
//! Somebody calls out to the player and asks them to fetch a bag. The player
//! says no and is asked again, says yes, picks the bag up, takes it back, and
//! walks its owner to a friend. On the way the player pushes her over: it all
//! goes on from where she was given the bag. A session carried on from a save
//! made then goes on in the same place, and there another answer leads to
//! another ending. The phone says that it is done, and offers it again.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Moment, Session, expect, lock};
use crate::play::{MissionState, MissionWatch};
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;
use ow_session::{PlayerActivity, PlayerStatus, SaveGame};
use ow_sound::NoiseKind;

/// Where whoever offers the mission stands, where the bag lies, where her
/// friend is and where a third waits, in metres east and north of the start.
const ADA_M: (f64, f64) = (-9.0, 8.0);
const BAG_M: (f64, f64) = (-16.0, 20.0);
const BO_M: (f64, f64) = (-24.0, 6.0);
/// How near somebody the player goes to talk to them, in metres.
const TALKS_WITHIN_M: f64 = 1.8;
/// The longest a player walks to anybody, in seconds.
const WALKS_S: f64 = 60.0;

/// The mission: `{A}`, `{B}` and `{C}` stand for its places.
const BAG: &str = "scenario bag\ntitle The blue bag\n\
    cast ada {A} 180 | Ada Fennimore\n\
    cast bo {C} 90 later | Bo Tranter\n\
    thing bag {B} | the blue bag\n\
    hail Excuse me! Have you got a minute?\n\
    step talk ada | Talk to Ada.\n\
    say I left a blue bag up the hill.\nsay Would you fetch it?\n\
    answer I will.\nanswer No, sorry.\nthen leave\n\
    stage search\nstep take bag | Find the blue bag.\n\
    stage found\nstep talk ada | Take the bag back to Ada.\n\
    say That is the one! Will you walk me to Bo?\n\
    answer Come along.\ndo give water 2\ndo come bo\ndo follow ada\n\
    answer For ten thousand dollars.\nneed money 1000000000\n\
    stage walk\nstep arrive ada {C} 4 | Walk Ada to Bo.\n\
    step talk bo | Talk to Bo.\n\
    say Thank you for bringing her.\n\
    answer It was nothing.\nthen kind\n\
    answer She said you would pay.\nthen paid\n\
    end kind | Ada and Bo are glad of you.\ndo thank ada\ndo thank bo\n\
    end paid | Bo pays, and looks at Ada.\ndo pay 2000\ndo wrong ada\n";

/// What the check of missions measured.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionReport {
    /// How far behind whoever was taken along came to be, in metres.
    pub behind_m: f64,
    /// What was told at the end of the first and the second session.
    pub endings: [String; 2],
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A mission with places on the made-up coast in it: `{A}`, `{B}` and so on
/// stand for places in metres east and north of the start.
pub(super) fn on_the_coast(text: &str, places: &[(f64, f64)]) -> Result<Scenario, String> {
    let coast = Coast::new()?;
    let mut text = text.to_owned();
    for (name, (east_m, north_m)) in ('A'..).zip(places) {
        let at = coast.place(*east_m, *north_m);
        let degrees = format!("{} {}", at.latitude_deg(), at.longitude_deg());
        text = text.replace(&format!("{{{name}}}"), &degrees);
    }
    Scenario::parse(&text).map_err(|error| error.to_string())
}

fn begin(
    physics: Box<dyn PhysicsPort>,
    mission: &Scenario,
    save: Option<SaveGame>,
) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.missions = vec![mission.clone()];
        config.load = save;
        // Nobody stops the player for what they do to her.
        for (rule, value) in [("law.sought_at", 1_000.0), ("ecology.plants", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

fn stands(session: &Session) -> MissionState {
    let watch = resource::<MissionWatch>(session);
    watch.missions.into_iter().next().unwrap_or_default()
}

/// How far somebody of the cast is from the player, in metres.
fn away_m(session: &Session, member: usize, at: &Moment) -> f64 {
    let place = stands(session).cast.get(member).copied().flatten();
    place.map_or(f64::INFINITY, |place| {
        let local = session.frame.to_local(place.to_ecef());
        (local.x - at.east_m).hypot(-local.z - at.north_m)
    })
}

/// Presses the use control where it is said to do something.
fn uses(session: &mut Session, offers: &str) -> Result<PlayerStatus, String> {
    // What somebody has just said is shown before what can be done.
    for _ in 0..(8.0 * super::RATE_HZ) as u32 {
        if session.status().prompt == offers {
            session.set(|input| input.use_presses += 1);
            session.run("using it", 0.2)?;
            return Ok(session.status());
        }
        session.step()?;
    }
    Err(format!(
        "{offers:?} is not offered but {:?}",
        session.status().prompt
    ))
}

fn says(session: &mut Session, answer: &str) -> Result<PlayerStatus, String> {
    let line = choice_for(&session.status(), answer)?;
    choose(session, line)
}

/// Goes from the bag's owner, who comes along, to her friend.
fn walks_her(session: &mut Session) -> Result<f64, String> {
    let mut behind_m: f64 = 0.0;
    session.until("Bo coming", 5.0, |_| true)?;
    walk_to(session, "walking to Bo", BO_M, TALKS_WITHIN_M, WALKS_S)?;
    let at = session.run("her catching up", 3.0)?;
    behind_m = behind_m.max(away_m(session, 0, &at));
    expect(behind_m < 5.0, || {
        format!("she did not come along but is {behind_m:.1} m away")
    })?;
    Ok(behind_m)
}

fn has(status: &PlayerStatus, words: &str) -> Result<(), String> {
    expect(status.scenario_text.contains(words), || {
        format!(
            "the player is not told {words:?} but {:?}",
            status.scenario_text
        )
    })
}

/// Goes through a mission on `physics` to one of its endings and, from a save
/// made on the way, to the other. Reports how it went, or says what went
/// wrong.
pub fn check_missions(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<MissionReport, String> {
    let mission = on_the_coast(BAG, &[ADA_M, BAG_M, BO_M])?;
    let mut session = begin(physics(), &mission, None)?;
    for _ in 0..(10.0 * super::RATE_HZ) as u32 {
        if !session.status().prompt.is_empty() {
            break;
        }
        session.step()?;
    }
    let hail = session.status().prompt;
    expect(hail.starts_with("Ada Fennimore: Excuse me!"), || {
        format!("nobody called out to the player: {hail:?}")
    })?;
    walk_to(
        &mut session,
        "walking to Ada",
        ADA_M,
        TALKS_WITHIN_M,
        WALKS_S,
    )?;
    let asked = uses(&mut session, "Press E to talk to Ada Fennimore")?;
    let lines = [
        "Ada Fennimore",
        "I left a blue bag up the hill.",
        "Would you fetch it?",
        "1 I will.",
        "2 No, sorry.",
        "0 Walk away",
    ];
    expect(asked.panel == lines, || {
        format!("she says {:?}", asked.panel)
    })?;
    session.run("listening", 1.0)?;
    let noises = lock(&session.shared).noises.clone();
    for kind in [NoiseKind::Says, NoiseKind::Asks] {
        expect(noises.iter().any(|noise| noise.kind == kind), || {
            format!("nothing was heard of what she says: {kind:?}")
        })?;
    }
    // No is an answer, and she asks again.
    let refused = says(&mut session, "No, sorry")?;
    expect(
        refused.panel.is_empty() && refused.scenario_text.is_empty() && !stands(&session).is_on,
        || format!("she does not take no for an answer: {refused:?}"),
    )?;
    expect(!refused.prompt.contains("Excuse me"), || {
        "she is still calling out to whoever has answered her".to_owned()
    })?;
    uses(&mut session, "Press E to talk to Ada Fennimore")?;
    let begun = says(&mut session, "I will")?;
    has(&begun, "Find the blue bag.")?;
    walk_to(&mut session, "walking to the bag", BAG_M, 1.0, WALKS_S)?;
    let found = uses(&mut session, "Press E to pick up the blue bag")?;
    has(&found, "Take the bag back to Ada.")?;
    walk_to(&mut session, "walking back", ADA_M, TALKS_WITHIN_M, WALKS_S)?;
    let had_cents = session.status().money_cents;
    let asked = uses(&mut session, "Press E to talk to Ada Fennimore")?;
    // What nobody could pay is not to be chosen.
    expect(asked.panel.len() == 4, || {
        format!("the answers are {:?}", asked.panel)
    })?;
    let along = says(&mut session, "Come along")?;
    has(&along, "Walk Ada to Bo.")?;

    // She is pushed over, and it goes on from where she said she would come.
    let mut at = walk_to(&mut session, "setting out", (-14.0, 14.0), 1.0, WALKS_S)?;
    session.run("the game being kept", 3.0)?;
    let save = resource::<SaveGame>(&session);
    let kept = save.missions.on.clone();
    expect(
        kept.is_some_and(|on| on.step == 3 && on.cast.first().is_some_and(|it| it.follows)),
        || format!("the save does not hold the mission: {:?}", save.missions),
    )?;
    for frame in 0..(20.0 * super::RATE_HZ) as u32 {
        if !stands(&session).failures.is_empty() {
            break;
        }
        if let Some(moment) = session.step()? {
            at = moment;
        }
        let ada = stands(&session).cast.first().copied().flatten();
        let Some(ada) = ada else { continue };
        let local = session.frame.to_local(ada.to_ecef());
        let (east, north) = (local.x - at.east_m, -local.z - at.north_m);
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = if east.hypot(north) > 0.8 { 0.4 } else { 0.0 };
            input.push_presses += u32::from(frame % 10 == 0);
        });
    }
    session.set(|input| input.forward = 0.0);
    let failures = stands(&session).failures;
    expect(failures == ["You hurt Ada Fennimore."], || {
        format!("harming her did this: {failures:?}")
    })?;
    session.run("it going on", 1.0)?;
    has(&session.status(), "Walk Ada to Bo.")?;
    let behind_m = walks_her(&mut session)?;
    uses(&mut session, "Press E to talk to Bo Tranter")?;
    let over = says(&mut session, "you would pay")?;
    has(&over, "Bo pays, and looks at Ada.")?;
    let earned = session.status().money_cents - had_cents;
    expect(earned == 2_000 && stands(&session).ended == Some(1), || {
        format!("it ended with {earned} cents: {:?}", stands(&session))
    })?;
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let jobs = says(&mut session, "Jobs")?;
    let again = choice_for(&jobs, "The blue bag: done, do it again")?;
    let sought = choose(&mut session, again)?;
    expect(
        sought.panel.is_empty() && sought.prompt.contains("A marker shows"),
        || {
            format!(
                "it cannot be done again: {:?} {:?}",
                sought.panel, sought.prompt
            )
        },
    )?;
    let frames = session.frames;

    // Another day, from the save, the other answer.
    let mut session = begin(physics(), &mission, Some(save))?;
    session.run("the world coming back", 1.0)?;
    has(&session.status(), "Walk Ada to Bo.")?;
    walks_her(&mut session)?;
    uses(&mut session, "Press E to talk to Bo Tranter")?;
    let kind = says(&mut session, "It was nothing")?;
    has(&kind, "glad of you")?;
    session.run("the game being kept", 3.0)?;
    let save = resource::<SaveGame>(&session);
    expect(
        save.missions.on.is_none()
            && (save.missions.done.iter())
                .map(|it| (it.id.as_str(), it.ending.as_str()))
                .eq([("bag", "kind")])
            && save
                .regard
                .iter()
                .filter(|(_, thinks)| *thinks > 0.0)
                .count()
                == 2,
        || format!("the save says {:?} and {:?}", save.missions, save.regard),
    )?;
    Ok(MissionReport {
        behind_m,
        endings: [over.scenario_text, kind.scenario_text],
        frames: frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_mission_is_offered_goes_wrong_is_kept_and_ends_as_the_player_decides() {
        let report = check_missions(|| Box::new(NullPhysics::new())).unwrap();
        assert_ne!(report.endings[0], report.endings[1], "{report:?}");
    }

    #[test]
    fn whoever_is_sent_walks_briskly_and_it_goes_wrong_once_at_a_time() {
        let tail = "scenario tail\ntitle Where to?\ncast ada {A} 180 | Ada Fennimore\n\
            step talk ada | Talk to Ada.\nsay Follow me.\n\
            answer I will.\ndo send ada {B}\nanswer No.\nthen leave\n\
            stage goes\nstep arrive ada {B} 3 | Go after Ada.\nway lost far ada 25\n\
            way late wait 600\nstage there\nstep talk ada | Talk to Ada.\nsay Here.\n\
            answer Fine.\nthen done\nfail lost | You have lost her.\nfail late | Too late.\nend done | There.\n";
        let mission = on_the_coast(tail, &[ADA_M, (-9.0, 80.0)]).unwrap();
        let mut session = begin(Box::new(NullPhysics::new()), &mission, None).unwrap();
        walk_to(&mut session, "walking", ADA_M, TALKS_WITHIN_M, WALKS_S).unwrap();
        uses(&mut session, "Press E to talk to Ada Fennimore").unwrap();
        let begun = says(&mut session, "I will").unwrap();
        assert!(begun.scenario_text.ends_with("10:00 left"), "{begun:?}");
        let mut lost_s = 0.0;
        while stands(&session).failures.is_empty() {
            assert!(lost_s < 13.0, "she walks too slowly");
            session.run("standing about", 0.5).unwrap();
            lost_s += 0.5;
        }
        assert!(lost_s > 7.0, "she ran: {lost_s}");
        session.run("it going on", 3.0).unwrap();
        assert_eq!(stands(&session).failures, ["You have lost her."]);
    }
}
