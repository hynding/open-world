//! The headless check of asking people things in a building.
//!
//! A player walks into a clinic and asks the nurse at the desk about the work, the place, the
//! weather, what goes on and the way somewhere, from the list and in their own words, and then
//! talks with somebody who sits there. What is typed changes what is said and nothing else.
//! Then the same desk with a dialogue adapter, whose words are used for small talk and never
//! for facts.

use super::halls::{NORTH_M, ask, at_the_desk_on, spot};
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::ServerPorts;
use crate::play::{AskingWatch, CabStop, HallWatch};
use ow_built::Hall;
use ow_null::ScriptedDialogue;
use ow_port_net::{Delivery, NetPort};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerStatus;

/// What the place is called that the way is asked to, and how far north of the start it is, in
/// metres.
const PLACE: (&str, f64) = ("Lookout Point", 400.0);
/// What the dialogue adapter says.
const BETTER: &str = "Between you and me, it is mostly feet.";
/// What is offered beside somebody who can be spoken to.
const TALK: &str = "Press E to talk to ";
/// How many lines the list has under what was said.
const CHOICES: usize = 9;

/// What the check of asking measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskingReport {
    /// How many questions were answered.
    pub answered: u32,
    /// How many of those were typed.
    pub typed: u32,
    /// How many typed lines nobody understood.
    pub puzzled: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Starts at the desk of a clinic, with a place to ask the way to, and opens the list there.
fn at_the_list(server_ports: ServerPorts) -> Result<Session, String> {
    let stop = CabStop {
        name: PLACE.0.to_owned(),
        place: Coast::new()?.place(0.0, NORTH_M + PLACE.1),
        heading_rad: 0.0,
    };
    let mut session = at_the_desk_on(server_ports, Hall::Clinic, |config| {
        config.cab_stops = vec![stop];
    })?;
    let offer = ask(&mut session, "Press E to ask at the clinic")?;
    choose(
        &mut session,
        choice_for(&offer, "Ask about something else")?,
    )?;
    Ok(session)
}

/// What somebody said last, on however many lines, and the lines to choose from.
fn told(status: &PlayerStatus) -> (String, Vec<String>) {
    let is_a_choice = |line: &String| line.starts_with(|first: char| first.is_ascii_digit());
    let lines = status.panel.iter().skip(1);
    let said: Vec<&str> = lines
        .clone()
        .take_while(|line| !is_a_choice(line))
        .map(String::as_str)
        .collect();
    (
        said.join(" "),
        lines
            .skip_while(|line| !is_a_choice(line))
            .cloned()
            .collect(),
    )
}

/// Asks by a line of the list. Returns the answer.
fn asked(session: &mut Session, line: &str) -> Result<String, String> {
    let choice = choice_for(&session.status(), line)?;
    Ok(told(&choose(session, choice)?).0)
}

/// Says something in one's own words. Returns the answer.
fn typed(session: &mut Session, words: &str) -> Result<String, String> {
    let line = ow_session::Chat {
        from: String::new(),
        text: words.to_owned(),
        to_group: false,
    };
    let client = session.simulation.client_mut().ok_or("no client half")?;
    let net: &mut dyn NetPort = client.ports_mut().net.as_mut();
    net.broadcast(Delivery::ReliableOrdered, line.encode())
        .map_err(|error| format!("{words:?} was not sent: {error:?}"))?;
    session.run("being answered", 0.4)?;
    Ok(told(&session.status()).0)
}

fn says(said: &str, part: &str, to: &str) -> Result<(), String> {
    expect(said.contains(part), || {
        format!("asked {to:?}, somebody should say {part:?}, not {said:?}")
    })
}

/// Has a player ask people things in a clinic on `physics`. Reports how it went, or says what
/// went wrong.
pub fn check_asking(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<AskingReport, String> {
    let null = || ServerPorts {
        physics: physics(),
        ..ServerPorts::null()
    };
    let mut session = at_the_list(null())?;
    let (_, choices) = told(&session.status());
    expect(choices.len() == CHOICES, || {
        format!("nine lines should be offered: {choices:?}")
    })?;
    for (line, part) in [
        ("What do you do?", "nurse"),
        ("What is this place?", "This is"),
        ("What will the weather be like?", "."),
        ("What is going on around here?", "."),
        ("What is there to do here?", PLACE.0),
        ("What do you think of me?", "."),
    ] {
        says(&asked(&mut session, line)?, part, line)?;
    }
    asked(&mut session, "How do I get somewhere?")?;
    let way = asked(&mut session, PLACE.0)?;
    says(&way, "north", PLACE.0)?;

    // The same in one's own words, which leave the list as it is.
    for (words, part) in [
        ("so what do you do all day?", "nurse"),
        ("where is the lookout?", "north"),
        ("¿Qué hora es?", "12:0"),
        ("thanks!", "."),
    ] {
        says(&typed(&mut session, words)?, part, words)?;
    }
    typed(&mut session, "purple elephants juggle triangles")?;
    let after = told(&session.status()).1;
    expect(after == choices, || {
        format!("typed words changed the list: {after:?}")
    })?;
    let watch: AskingWatch = resource(&session);
    expect(watch.typed == 5 && watch.puzzled == 1, || {
        format!("five lines were typed, one of them nonsense: {watch:?}")
    })?;
    asked(&mut session, "Back")?;
    choose(&mut session, 0)?;

    talk_to_a_sitter(&mut session)?;
    let watch: AskingWatch = resource(&session);
    let frames = session.frames + with_a_dialogue_adapter(null())?;
    Ok(AskingReport {
        answered: watch.answered,
        typed: watch.typed,
        puzzled: watch.puzzled,
        frames,
    })
}

/// Walks up to somebody who sits in the hall and asks what brings them there.
fn talk_to_a_sitter(session: &mut Session) -> Result<(), String> {
    let stands = session.run("looking for somebody", 0.2)?;
    let desk = (stands.east_m, stands.north_m);
    let halls: HallWatch = resource(session);
    let away = |at: &(f64, f64)| (at.0 - desk.0).hypot(at.1 - desk.1);
    let mut sitters: Vec<(f64, f64)> = halls
        .taken
        .iter()
        .map(|place| spot(session, *place))
        .collect();
    sitters.sort_by(|a, b| away(a).total_cmp(&away(b)));
    // Straight ahead a table may stand in the way, or a free seat may be nearer: then the next.
    let mut offered = Vec::new();
    for sits in sitters {
        let is_there = walk_to(session, "walking up to somebody seated", sits, 0.7, 8.0).is_ok();
        session.set(|input| input.forward = 0.0);
        session.run("standing by them", 0.3)?;
        offered.push((is_there, session.status().prompt));
        if offered.last().is_some_and(|(_, it)| it.starts_with(TALK)) {
            break;
        }
        walk_to(session, "walking back", desk, 0.4, 20.0)?;
    }
    expect(
        offered.last().is_some_and(|(_, it)| it.starts_with(TALK)),
        || format!("whoever sits there should be spoken to, not {offered:?}"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("speaking to them", 0.3)?;
    let why = asked(session, "What brings you here?")?;
    expect(why.contains("knee") || why.contains("check-up"), || {
        format!("somebody in a clinic says {why:?}")
    })?;
    let left = choose(session, 0)?;
    expect(left.panel.is_empty(), || {
        format!("the talk is not over: {left:?}")
    })
}

/// The desk again with a dialogue adapter: small talk is in its words, facts are not. Returns
/// how many frames it took.
fn with_a_dialogue_adapter(mut server_ports: ServerPorts) -> Result<u32, String> {
    server_ports.dialogue = Box::new(ScriptedDialogue::new([BETTER.to_owned()]));
    let mut session = at_the_list(server_ports)?;
    says(&asked(&mut session, "What do you do?")?, BETTER, "with one")?;
    says(&typed(&mut session, "tell me a joke")?, BETTER, "a joke")?;
    let way = typed(&mut session, "where is Lookout Point?")?;
    says(&way, "north", "the way")?;
    Ok(session.frames)
}

#[cfg(test)]
mod tests {
    use super::super::together::table;
    use super::*;
    use crate::play::InTalk;
    use ow_null::NullPhysics;

    #[test]
    fn people_in_a_clinic_answer_on_the_null_engine() {
        let report = check_asking(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.answered > 12, "{report:?}");
    }

    #[test]
    fn what_is_said_to_somebody_of_the_town_is_not_read_by_other_players() {
        let mut table = table(Box::new(NullPhysics::new()), |_| {}).unwrap();
        table.sit_as("Ada", 11);
        table.sit_as("Bo", 12);
        table
            .until("both in the world", 30.0, |table| table.everyone_sees(1))
            .unwrap();
        let ada = table.seats[0].peer;
        let last = |table: &super::super::together::Table, seat: usize| {
            let session = table.seats[seat].client.session();
            session.chat.last().map(|chat| chat.text.clone())
        };
        table.seats[0].say("Where is the pier?");
        for _ in 0..120 {
            let talk = InTalk([ada].into_iter().collect());
            table.server.world_mut().insert_resource(talk);
            table.step();
        }
        assert_eq!(last(&table, 0).as_deref(), Some("Where is the pier?"));
        assert_ne!(last(&table, 1).as_deref(), Some("Where is the pier?"));
        table.seats[0].say("Hello, Bo!");
        table.run(1.0);
        assert_eq!(last(&table, 1).as_deref(), Some("Hello, Bo!"));
    }
}
