//! The headless check of looking at things and changing them while the world runs.
//!
//! In a world of their own a player lists what is about, looks at one thing of each kind and is
//! told what it is, what it does and why. They change each kind by typing, and a recording of
//! all that plays back to the same world. On a shared server somebody who does not run it may
//! look and change nothing, whatever their client sends; a moderator may.

use super::replay::replay;
use super::together::{Table, table_on};
use super::{Coast, Session, expect, lock};
use crate::Moderators;
use crate::play::Recording;
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::Readout;
use ow_math::DVec3;
use ow_null::NullScript;
use ow_port_net::{Delivery, NetPort};
use ow_port_physics::PhysicsPort;
use ow_session::{Inspection, PlayerActivity, Shown};

/// How high the eyes of somebody are, in metres.
const EYES_M: f64 = 1.6;
/// How high over its foot each kind of thing is looked at, in metres.
const KINDS: [(&str, f64); 5] = [
    ("person", 0.9),
    ("vehicle", 0.5),
    ("building", 2.6),
    ("tree", 1.0),
    ("thing", 0.4),
];
/// Where a tree stands, in metres east and north of the start.
const TREE_M: (f64, f64) = (-7.0, 5.0);
/// How long is waited for an answer, in seconds.
const ANSWER_S: f64 = 3.0;
/// How many of a kind are tried before none of it can be looked at.
const TRIES: usize = 8;

/// What the check of looking at things measured.
#[derive(Debug, Clone, PartialEq)]
pub struct InspectReport {
    /// What was looked at: of each kind what it is, what it did and the first reason.
    pub seen: Vec<String>,
    /// What was said of each line that changed something.
    pub changed: Vec<String>,
    /// How many digests the recording had, all of which the replay came to.
    pub digests: u64,
    /// What somebody was told who may not change anything.
    pub refused: String,
}

fn send(net: &mut dyn NetPort, ask: &Inspection) -> Result<(), String> {
    net.broadcast(Delivery::ReliableOrdered, ask.encode())
        .map_err(|error| error.to_string())
}

fn ask(session: &mut Session, what: &Inspection) -> Result<(), String> {
    lock(&session.shared).inspect_news.clear();
    let client = session.simulation.client_mut().ok_or("no client half")?;
    send(client.ports_mut().net.as_mut(), what)
}

fn last_said(news: &[Inspection]) -> Option<Vec<String>> {
    news.iter().rev().find_map(|it| match it {
        Inspection::Said(lines) => Some(lines.clone()),
        _ => None,
    })
}

fn last_shown(news: &[Inspection]) -> Option<Shown> {
    news.iter().rev().find_map(|it| match it {
        Inspection::Shown(shown) => Some(shown.clone()),
        _ => None,
    })
}

/// Types a line and waits for the answer.
fn say(session: &mut Session, line: &str) -> Result<Vec<String>, String> {
    ask(session, &Inspection::Line(line.to_owned()))?;
    for _ in 0..(ANSWER_S * super::RATE_HZ) as u32 {
        session.step()?;
        if let Some(said) = last_said(&lock(&session.shared).inspect_news) {
            return Ok(said);
        }
    }
    Err(format!("nobody answered \"{line}\""))
}

/// What was told within a little while, of which something has to be.
fn told(session: &mut Session) -> Result<Option<Readout>, String> {
    session.run("being told of it", 0.5)?;
    let shown = last_shown(&lock(&session.shared).inspect_news);
    Ok(shown.and_then(|shown| shown.readout))
}

fn fact(readout: &Readout, name: &str) -> Option<String> {
    let mut facts = readout.facts.iter();
    facts
        .find(|it| it.name == name)
        .map(|it| it.value.to_owned())
}

/// The way from the eyes of a player to a thing.
fn towards(from: Geodetic, to: DVec3) -> Inspection {
    let up = LocalFrame::at(from).up;
    let eye = from.to_ecef() + up * EYES_M;
    Inspection::Look {
        eye,
        along: (to - eye).normalize_or(DVec3::X).as_vec3(),
    }
}

/// Lists what there is of a kind, and looks at the first of it that is in plain sight. Returns
/// its number in the list and what is told of it.
fn look_at_one(session: &mut Session, kind: &str, high_m: f64) -> Result<(usize, Readout), String> {
    let listed = say(session, &format!("near {kind} 140"))?;
    let count = listed.iter().filter(|it| it.contains(": ")).count();
    let mut tried = Vec::new();
    for number in 1..=count.min(TRIES) {
        say(session, &format!("near {kind} 140"))?;
        say(session, &format!("pick {number}"))?;
        let Some(held) = told(session)? else {
            continue;
        };
        let at = fact(&held, "at").ok_or("nobody says where it is")?;
        let at: Vec<f64> = at.split(' ').filter_map(|it| it.parse().ok()).collect();
        let [latitude, longitude] = at[..] else {
            return Err(format!("that is no place: {at:?}"));
        };
        let here = lock(&session.shared).followed.ok_or("nobody is followed")?;
        let mut foot = Geodetic::from_degrees(latitude, longitude, here.height_m);
        foot.height_m = session.coast.height_m(foot).unwrap_or(here.height_m) + high_m;
        say(session, "leave")?;
        ask(session, &towards(here, foot.to_ecef()))?;
        let seen = told(session)?;
        let instead = seen.as_ref().map(|seen| seen.title.clone());
        if let Some(seen) = seen.filter(|seen| {
            fact(seen, "number") == fact(&held, "number") && seen.title == held.title
        }) {
            return Ok((number, seen));
        }
        tried.push((held.title, instead));
    }
    Err(format!(
        "no {kind} can be looked at of {listed:?}; tried {tried:?}"
    ))
}

/// Gives a line and asks that what it does is said so.
fn change(
    session: &mut Session,
    line: &str,
    says: &str,
    changed: &mut Vec<String>,
) -> Result<(), String> {
    let said = say(session, line)?;
    let is_done = said.iter().any(|it| it.contains(says));
    expect(is_done, || format!("\"{line}\" was answered {said:?}"))?;
    changed.extend(said);
    Ok(())
}

fn alone(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<(Vec<String>, Vec<String>, u64), String> {
    let mut coast = Coast::with_town()?;
    coast.spreading_tree_m = Some(TREE_M);
    let mut session = Session::start(physics(), coast, |config| {
        config.record = true;
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("people and cars coming out", 8.0)?;
    expect(lock(&session.shared).inspect_news.is_empty(), || {
        "something is told of things though nobody looks".to_owned()
    })?;

    let mut seen = Vec::new();
    let mut changed = Vec::new();
    for (kind, high_m) in KINDS {
        let (_, told) = look_at_one(&mut session, kind, high_m)?;
        let is_whole = !told.doing.is_empty() && !told.why.is_empty() && !told.changes.is_empty();
        expect(is_whole, || {
            format!("too little is told of a {kind}: {told:?}")
        })?;
        // A line of its own refuses what makes no sense for it.
        let nonsense = if kind == "tree" { "fill" } else { "burn" };
        let said = say(&mut session, nonsense)?;
        expect(said.iter().any(|it| it.contains("does nothing")), || {
            format!("\"{nonsense}\" for a {kind} was answered {said:?}")
        })?;
        say(&mut session, "keep")?;
        match kind {
            "person" => {
                change(&mut session, "stop", "They stay", &mut changed)?;
                let doing = told_now(&mut session)?.doing;
                expect(doing == "stands where they are", || {
                    format!("somebody told to stay {doing}")
                })?;
                change(&mut session, "on", "They go on", &mut changed)?;
                change(&mut session, "knock", "They fall", &mut changed)?;
                let doing = told_now(&mut session)?.doing;
                expect(doing == "lies on the ground", || {
                    format!("somebody knocked over {doing}")
                })?;
                change(&mut session, "heal", "well again", &mut changed)?;
            }
            "tree" => {
                change(&mut session, "set health 50%", "0.50", &mut changed)?;
                let strength = fact(&told_now(&mut session)?, "strength");
                expect(strength.as_deref() == Some("50%"), || {
                    format!("the strength of a tree is {strength:?}")
                })?;
                change(&mut session, "fell", "Down it comes", &mut changed)?;
                let doing = told_now(&mut session)?.doing;
                expect(doing == "is down", || format!("a felled tree {doing}"))?;
                change(&mut session, "mend", "as it was", &mut changed)?;
            }
            "building" => {
                change(&mut session, "collapse", "fell", &mut changed)?;
                let doing = told_now(&mut session)?.doing;
                expect(doing == "has fallen", || {
                    format!("a building that was brought down {doing}")
                })?;
                change(&mut session, "mend", "as it was built", &mut changed)?;
            }
            "thing" => {
                change(&mut session, "fell", "Down it comes", &mut changed)
                    .or_else(|_| change(&mut session, "push", "It goes", &mut changed))?;
            }
            _ => {
                change(&mut session, "set fuel 25%", "0.25", &mut changed)?;
                change(&mut session, "remove", "gone", &mut changed)?;
            }
        }
        say(&mut session, "leave")?;
        seen.push(format!(
            "{} {}: {}",
            told.title,
            told.doing,
            told.why.first().cloned().unwrap_or_default()
        ));
    }

    change(&mut session, "money 12.5", "You have", &mut changed)?;
    change(&mut session, "give water 2", "2 more", &mut changed)?;
    change(&mut session, "hour 15", "went on", &mut changed)?;
    change(&mut session, "weather rain", "rain", &mut changed)?;
    change(
        &mut session,
        "rule traffic.speed_scale 0.5",
        "0.5 now",
        &mut changed,
    )?;
    change(
        &mut session,
        "rule world.gravity_m_s2 5",
        "5 now",
        &mut changed,
    )?;
    let rules = say(&mut session, "rules world.gravity")?;
    expect(rules == ["world.gravity_m_s2 = 5"], || {
        format!("the rules in force are {rules:?}")
    })?;
    // A law that is laid anew leaves what was changed before as it is.
    let rules = say(&mut session, "rule traffic.speed_scale")?;
    expect(rules.iter().any(|it| it.contains("= 0.5")), || {
        format!("changing one rule undid another: {rules:?}")
    })?;
    for (line, says) in [
        ("rule traffic.nonsense 1", "no rule"),
        ("rule session.max_players 2", "when a world begins"),
        ("rule world.gravity_m_s2 -5", "world.gravity_m_s2"),
        ("give nonsense", "There is no"),
        ("frobnicate", "Type help"),
    ] {
        let said = say(&mut session, line)?;
        expect(said.iter().any(|it| it.contains(says)), || {
            format!("\"{line}\" was answered {said:?}")
        })?;
    }
    change(&mut session, "me", "hold on", &mut changed)?;
    let me = told_now(&mut session)?;
    expect(fact(&me, "money").is_some(), || {
        format!("a player is told of themselves: {me:?}")
    })?;
    ask(&mut session, &Inspection::Close)?;
    session.run("the world going on", 4.0)?;
    expect(lock(&session.shared).inspect_news.is_empty(), || {
        "something is told of things though nobody looks any more".to_owned()
    })?;

    let recording: Recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned()
        .ok_or("the session kept no recording")?;
    let read = Recording::decode(&recording.encode())
        .map_err(|error| format!("the recording does not read back: {error}"))?;
    // The same coast, tree and all: a body the fewer shows in how somebody falls.
    let mut coast = Coast::with_town()?;
    coast.spreading_tree_m = Some(TREE_M);
    let outcome = replay(&read, &coast, physics(), Box::new(NullScript::new()))?;
    expect(outcome.matched() && outcome.compared > 10, || {
        format!("the replay did not match the recording: {outcome:?}")
    })?;
    Ok((seen, changed, outcome.compared))
}

fn told_now(session: &mut Session) -> Result<Readout, String> {
    session.run("what it does now", 0.5)?;
    let shown = last_shown(&lock(&session.shared).inspect_news);
    let readout = shown.and_then(|shown| shown.readout);
    readout.ok_or_else(|| "nothing new is told of what changed".to_owned())
}

/// What the player in a seat is told of a line.
fn said_to(table: &mut Table, seat: usize, line: &str) -> Result<Vec<String>, String> {
    let held = table.seats.get_mut(seat).ok_or("nobody sits there")?;
    lock(&held.shared).inspect_news.clear();
    let net = held.client.ports_mut().net.as_mut();
    send(net, &Inspection::Line(line.to_owned()))?;
    let answer = |table: &Table| last_said(&lock(&table.seats[seat].shared).inspect_news);
    table.until("an answer", ANSWER_S, |table| answer(table).is_some())?;
    Ok(answer(table).unwrap_or_default())
}

fn together(physics: Box<dyn PhysicsPort>) -> Result<String, String> {
    let mut table = table_on(&Coast::with_town()?, physics, |_| {})?;
    table.sit_as("Ada", 11);
    table.sit_as("Bo", 12);
    table.until("both being there", 30.0, |table| {
        let mut seats = table.seats.iter();
        seats.all(|seat| seat.activity() == Some(PlayerActivity::OnFoot))
    })?;
    table.run(1.0);
    for line in [
        "money 100",
        "hour 3",
        "near",
        "find ada",
        "rule world.gravity_m_s2 1",
        "quake 7",
        "hold",
    ] {
        let said = said_to(&mut table, 1, line)?;
        let is_refused = said.len() == 1
            && (said[0].contains("moderator") || said[0].contains("world of your own"));
        expect(is_refused, || {
            format!("somebody who does not run the server typed \"{line}\" and got {said:?}")
        })?;
    }
    let refused = said_to(&mut table, 1, "money 100")?.join(" ");

    // He may look at Ada, whose money is not told him, and is offered no change.
    let ada = lock(&table.seats[0].shared).followed.ok_or("no Ada")?;
    let bo = lock(&table.seats[1].shared).followed.ok_or("no Bo")?;
    lock(&table.seats[1].shared).inspect_news.clear();
    let look = towards(bo, ada.to_ecef() + LocalFrame::at(ada).up);
    send(table.seats[1].client.ports_mut().net.as_mut(), &look)?;
    table.run(1.5);
    let shown = last_shown(&lock(&table.seats[1].shared).inspect_news);
    let readout = shown.and_then(|it| it.readout).ok_or("Bo sees nobody")?;
    expect(
        readout.title.starts_with("Ada")
            && fact(&readout, "money").is_none()
            && readout.changes.is_empty(),
        || format!("Bo is told {readout:?}"),
    )?;
    // From far off nobody looks through the eyes of a camera they say they have.
    let up = LocalFrame::at(bo).up;
    let far = Inspection::Look {
        eye: bo.to_ecef() + up * 500.0,
        along: -up.as_vec3(),
    };
    send(table.seats[1].client.ports_mut().net.as_mut(), &far)?;
    table.run(1.5);
    let shown = last_shown(&lock(&table.seats[1].shared).inspect_news);
    expect(shown.is_some_and(|it| it.readout.is_none()), || {
        "Bo sees from half a kilometre up".to_owned()
    })?;

    // Once he helps to run it, he may.
    let world = table.server.world_mut();
    let mut list = world
        .resource::<Moderators>()
        .map(|it| it.0.clone())
        .unwrap_or_default();
    list.appoint(12, "Bo");
    world.insert_resource(Moderators(list));
    let said = said_to(&mut table, 1, "money 100")?;
    expect(said.iter().any(|it| it.starts_with("You have")), || {
        format!("a moderator got {said:?}")
    })?;
    Ok(refused)
}

/// Looks at things and changes them on the adapter `physics` makes, and reports what was told,
/// or says what went wrong.
pub fn check_inspect(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<InspectReport, String> {
    let (seen, changed, digests) = alone(&physics)?;
    let refused = together(physics())?;
    Ok(InspectReport {
        seen,
        changed,
        digests,
        refused,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn one_thing_of_each_kind_is_looked_at_and_changed() {
        let report = check_inspect(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.seen.len(), KINDS.len());
    }
}
