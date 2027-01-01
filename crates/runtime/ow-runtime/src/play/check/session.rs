//! The headless check of joining, talking and being put out.
//!
//! One server on a slow in-process network. A player joins by name and
//! is welcomed; one with the same name is given another; one who says
//! nothing is not let in; one speaking another version, and one more
//! than the session holds, are refused and told why. What a member
//! says reaches everyone, but not more than a few lines at once. A
//! member is put out. A member who loses their connection and comes
//! back finds themselves where they were. A banned member cannot come
//! back.

use super::together::{DELAY_SECONDS, Table, table};
use super::{expect, lock};
use crate::{
    AdminRequest, AdminRequests, Bans, Members, Moderators, Reached, ServerBoard, ServerName,
};
use ow_port_net::{Delivery, NetPort};
use ow_port_physics::PhysicsPort;
use ow_session::{
    BanList, Hello, ModeratorList, PLAY_FORMAT_VERSION, PlayerActivity, RefusalReason,
};

/// How many players the session of this check holds.
const HOLDS: usize = 3;
/// Where the car is parked, in metres east of the start.
const CAR_EAST_M: f64 = 3.5;
/// Where the car is parked, in metres north of the start.
const CAR_NORTH_M: f64 = 7.0;
/// How near the car's middle is near enough to get in, in metres.
const CAR_NEAR_M: f64 = 2.8;
/// How long the check allows for a message to go and its answer to
/// come back, in seconds.
const ANSWER_S: f64 = 4.0 * DELAY_SECONDS + 1.0;

/// How long it takes for ten lines said at once to be forgotten, in
/// seconds: the span over which talk is counted, and a second.
const CHAT_REST_S: f64 = 11.0;

/// What the check of a session's door measured.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionReport {
    /// The name given to the second player who asked for "Ada".
    pub second_name: String,
    /// What the player speaking another version was told.
    pub wrong_version_words: String,
    /// How many of ten lines said at once were passed on.
    pub lines_passed_on: usize,
    /// How far the player who came back was from where they left, in
    /// metres.
    pub back_within_m: f64,
    /// Whether a player cut off at the wheel of a car came back to it.
    pub back_at_the_wheel: bool,
    /// How many frames the session took.
    pub frames: u32,
}

fn ask(table: &mut Table, request: AdminRequest) {
    table
        .server
        .world_mut()
        .insert_resource(AdminRequests(vec![request]));
}

fn welcomed(table: &Table, seat: usize) -> Option<String> {
    table.seats.get(seat).and_then(|seat| {
        seat.client
            .session()
            .welcome
            .as_ref()
            .map(|welcome| welcome.name.clone())
    })
}

fn refused(table: &Table, seat: usize) -> Option<(RefusalReason, String)> {
    table.seats.get(seat).and_then(|seat| {
        seat.client
            .session()
            .refusal
            .as_ref()
            .map(|refusal| (refusal.reason, refusal.words.clone()))
    })
}

/// Runs the session on the adapter `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_session(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SessionReport, String> {
    let mut table = table(physics(), |config| {
        let _ = config.rules.set("session.max_players", HOLDS as f64);
    })?;
    table
        .server
        .world_mut()
        .insert_resource(ServerName("The bay".to_owned()));

    // Ada joins and is welcomed; a second Ada is given another name.
    table.sit_as("Ada", 11);
    table.until("Ada being welcomed", ANSWER_S, |table| {
        welcomed(table, 0).is_some()
    })?;
    let welcome = table.seats[0]
        .client
        .session()
        .welcome
        .clone()
        .ok_or("no welcome")?;
    expect(
        welcome.name == "Ada" && welcome.server_name == "The bay" && !welcome.back,
        || format!("Ada was welcomed oddly: {welcome:?}"),
    )?;
    // The welcome says where players start and what is in force.
    let told = ow_rules::RuleSet::parse(&welcome.rules)
        .map_err(|error| format!("the welcome's rules do not read: {error}"))?;
    expect(
        told.get("session.max_players") == Some(HOLDS as f64)
            && told.get("character.run_speed_m_s").is_some(),
        || format!("the welcome told these rules: {}", welcome.rules),
    )?;
    expect(
        welcome.start.is_some_and(|start| {
            [start.latitude_rad, start.longitude_rad, start.heading_rad]
                .iter()
                .all(|value| value.is_finite())
        }),
        || "the welcome did not say where players start".to_owned(),
    )?;
    table.sit_as("Ada", 12);
    table.until("a second Ada being welcomed", ANSWER_S, |table| {
        welcomed(table, 1).is_some()
    })?;
    let second_name = welcomed(&table, 1).unwrap_or_default();
    expect(second_name == "Ada 2", || {
        format!("the second Ada was called {second_name:?}")
    })?;
    table.until("both standing in the world", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    table.until("both knowing who is here", ANSWER_S, |table| {
        table.seats.iter().all(|seat| {
            let roster = &seat.client.session().roster;
            roster.members.len() == 2 && roster.members.iter().all(|(_, figure)| figure.is_some())
        })
    })?;

    // Someone who says nothing is not let in, however long they try.
    table.sit_silent();
    table.run(2.0);
    expect(
        table.seats[2].activity().is_none() && table.everyone_but(2, 1),
        || {
            format!(
                "a client that never said hello was let into the world: {:?}",
                table
                    .seats
                    .iter()
                    .map(|seat| (seat.activity(), lock(&seat.shared).people.len()))
                    .collect::<Vec<_>>()
            )
        },
    )?;
    table.leave(2);

    // Another version is refused and told which to get.
    table.sit_silent();
    let other = Hello {
        play_version: PLAY_FORMAT_VERSION + 1,
        name: "Old".to_owned(),
        token: 13,
        handed: false,
        invitation: String::new(),
        watches: false,
    };
    let _ = table.seats[2]
        .client
        .ports_mut()
        .net
        .broadcast(Delivery::ReliableOrdered, other.encode());
    table.until("another version being refused", ANSWER_S, |table| {
        refused(table, 2).is_some()
    })?;
    let (reason, wrong_version_words) = refused(&table, 2).ok_or("no refusal")?;
    expect(
        reason == RefusalReason::WrongVersion
            && wrong_version_words.contains(&PLAY_FORMAT_VERSION.to_string())
            && table.seats[2].client.session().ended.is_some(),
        || format!("another version was answered {reason:?}: {wrong_version_words}"),
    )?;
    table.seats.remove(2);

    // The session holds three: a fourth is told it is full.
    table.sit_as("Bo", 14);
    table.until("Bo being welcomed", ANSWER_S, |table| {
        welcomed(table, 2).is_some()
    })?;
    table.sit_as("Cy", 15);
    table.until("a fourth being refused", ANSWER_S, |table| {
        refused(table, 3).is_some()
    })?;
    expect(
        refused(&table, 3).is_some_and(|(reason, _)| reason == RefusalReason::Full),
        || format!("a fourth player was answered {:?}", refused(&table, 3)),
    )?;
    table.seats.remove(3);
    table.until("three standing in the world", 30.0, |table| {
        table.everyone_sees(2)
    })?;

    // What Ada says reaches all three, by name; ten lines at once do not.
    let heard_before = table.seats[2].client.session().chat_count;
    table.seats[0].say("Race you to the pier.");
    table.until("everyone hearing Ada", ANSWER_S, |table| {
        table.seats.iter().all(|seat| {
            seat.client
                .session()
                .chat
                .last()
                .is_some_and(|chat| chat.from == "Ada" && chat.text == "Race you to the pier.")
        })
    })?;
    for line in 0..10 {
        table.seats[1].say(&format!("line {line}"));
    }
    table.run(ANSWER_S);
    let lines_passed_on = (table.seats[2].client.session().chat_count - heard_before - 1) as usize;
    expect(lines_passed_on == 5, || {
        format!("{lines_passed_on} of ten lines said at once were passed on")
    })?;

    // Bo will not hear Ada: the others still do, only he is told, and the
    // line that asked for it is nobody's to read. Then he hears her again.
    table.run(CHAT_REST_S);
    let last_heard = |table: &Table, seat: usize| {
        table.seats[seat]
            .client
            .session()
            .chat
            .last()
            .map(|chat| (chat.from.clone(), chat.text.clone()))
            .unwrap_or_default()
    };
    table.seats[2].say("/mute ada");
    table.until("Bo being told Ada is muted", ANSWER_S, |table| {
        last_heard(table, 2) == (String::new(), "You no longer hear Ada.".to_owned())
    })?;
    table.seats[0].say("Can you hear me?");
    table.run(ANSWER_S);
    expect(
        last_heard(&table, 1).1 == "Can you hear me?"
            && last_heard(&table, 0).1 == "Can you hear me?"
            && last_heard(&table, 2).1 == "You no longer hear Ada.",
        || {
            format!(
                "with Ada muted by Bo the three last heard {:?}, {:?} and {:?}",
                last_heard(&table, 0),
                last_heard(&table, 1),
                last_heard(&table, 2)
            )
        },
    )?;
    table.seats[2].say("/unmute Ada");
    table.run(ANSWER_S);
    table.seats[0].say("And now?");
    table.until("Bo hearing Ada again", ANSWER_S, |table| {
        last_heard(table, 2) == ("Ada".to_owned(), "And now?".to_owned())
    })?;

    // Bo walks off, loses the connection, and comes back to where he was.
    lock(&table.seats[2].shared).input.forward = 1.0;
    table.run(3.0);
    lock(&table.seats[2].shared).input.forward = 0.0;
    table.run(1.0);
    let left_at = table.seats[2]
        .own(&table.frame)
        .ok_or("Bo does not know where he is")?;
    expect(left_at.0.hypot(left_at.1) > 5.0, || {
        format!("Bo did not walk off: {left_at:?}")
    })?;
    let bo = table.seats[2].peer;
    table.hub.cut(bo);
    table.until("Bo being seen to go", ANSWER_S + 5.0, |table| {
        table.everyone_but(2, 1)
    })?;
    table.seats.remove(2);
    table.sit_as("Bo", 14);
    table.until("Bo being welcomed back", ANSWER_S, |table| {
        welcomed(table, 2).is_some()
    })?;
    expect(
        table.seats[2]
            .client
            .session()
            .welcome
            .as_ref()
            .is_some_and(|welcome| welcome.back),
        || "Bo came back and was welcomed as a stranger".to_owned(),
    )?;
    table.until("Bo standing in the world again", 30.0, |table| {
        table.seats[2].activity() == Some(PlayerActivity::OnFoot) && table.everyone_sees(2)
    })?;
    table.run(1.0);
    let back_at = table.seats[2]
        .own(&table.frame)
        .ok_or("Bo does not know where he is")?;
    let back_within_m = (back_at.0 - left_at.0).hypot(back_at.1 - left_at.1);
    expect(back_within_m < 0.5, || {
        format!("Bo came back {back_within_m:.1} m from where he left")
    })?;

    // Ada 2 is put out, and may come back; then banned, and may not.
    ask(&mut table, AdminRequest::Kick("Ada 2".to_owned()));
    table.until("Ada 2 being put out", ANSWER_S, |table| {
        refused(table, 1).is_some_and(|(reason, _)| reason == RefusalReason::Kicked)
            && table.everyone_but(1, 1)
    })?;
    table.seats.remove(1);
    table.sit_as("Ada 2", 12);
    table.until("Ada 2 coming back after being put out", ANSWER_S, |table| {
        welcomed(table, 2).is_some()
    })?;
    expect(
        table.seats[2]
            .client
            .session()
            .welcome
            .as_ref()
            .is_some_and(|welcome| !welcome.back),
        || "someone put out was put back where they were".to_owned(),
    )?;
    ask(&mut table, AdminRequest::Ban("Ada 2".to_owned()));
    table.until("Ada 2 being banned", ANSWER_S, |table| {
        refused(table, 2).is_some_and(|(reason, _)| reason == RefusalReason::Banned)
    })?;
    table.seats.remove(2);
    table.sit_as("Someone else", 12);
    table.until("the banned device being refused", ANSWER_S, |table| {
        refused(table, 2).is_some()
    })?;
    expect(
        refused(&table, 2).is_some_and(|(reason, _)| reason == RefusalReason::Banned),
        || format!("a banned device was answered {:?}", refused(&table, 2)),
    )?;
    table.seats.remove(2);
    // The list written out and read back, as a server that starts again
    // does, keeps them out still; lifting the ban lets them in.
    let kept = table
        .server
        .world()
        .resource::<Bans>()
        .map(|bans| bans.0.to_text())
        .ok_or("the server keeps no list of bans")?;
    let read = BanList::parse(&kept).map_err(|error| format!("the kept bans: {error}"))?;
    table.server.world_mut().insert_resource(Bans(read));
    table.sit_as("Someone else", 12);
    table.until(
        "the device being refused by the kept list",
        ANSWER_S,
        |table| refused(table, 2).is_some_and(|(reason, _)| reason == RefusalReason::Banned),
    )?;
    table.seats.remove(2);
    ask(&mut table, AdminRequest::Unban("Ada 2".to_owned()));
    table.run(ANSWER_S);
    table.sit_as("Someone else", 12);
    table.until(
        "the device coming in once the ban is lifted",
        ANSWER_S,
        |table| welcomed(table, 2).is_some(),
    )?;
    ask(&mut table, AdminRequest::Kick("Someone else".to_owned()));
    table.until("them being put out", ANSWER_S, |table| {
        refused(table, 2).is_some()
    })?;
    table.seats.remove(2);
    ask(&mut table, AdminRequest::Say("Closing soon.".to_owned()));
    table.until("the server being heard", ANSWER_S, |table| {
        table.seats.iter().all(|seat| {
            seat.client
                .session()
                .chat
                .last()
                .is_some_and(|chat| chat.from.is_empty() && chat.text == "Closing soon.")
        })
    })?;

    check_blocking(&mut table)?;
    check_moderator(&mut table)?;
    check_laws(&mut table)?;
    check_board(&mut table)?;

    // Ada walks to the car, takes the wheel, is cut off at it and comes
    // back to it.
    let car = (CAR_EAST_M, CAR_NORTH_M);
    table.until("Ada reaching the car", 20.0, |table| {
        let Some(at) = table.seats[0].own(&table.frame) else {
            return false;
        };
        let (east, north) = (car.0 - at.0, car.1 - at.1);
        let near = east.hypot(north) < CAR_NEAR_M;
        let mut shared = lock(&table.seats[0].shared);
        shared.input.heading_rad = east.atan2(north) as f32;
        shared.input.forward = if near { 0.0 } else { 1.0 };
        near
    })?;
    lock(&table.seats[0].shared).input.use_presses += 1;
    table.until("Ada taking the wheel", ANSWER_S, |table| {
        table.seats[0].activity() == Some(PlayerActivity::Driving)
    })?;
    let ada = table.seats[0].peer;
    table.hub.cut(ada);
    table.until("Ada being seen to go", ANSWER_S + 5.0, |table| {
        table.seats.iter().skip(1).all(|seat| {
            seat.client
                .session()
                .roster
                .members
                .iter()
                .all(|(name, _)| name != "Ada")
        })
    })?;
    table.seats.remove(0);
    table.sit_as("Ada", 11);
    let last = table.seats.len() - 1;
    let back_at_the_wheel = table
        .until("Ada being back at the wheel", 30.0, |table| {
            table.seats[last].activity() == Some(PlayerActivity::Driving)
        })
        .is_ok();
    expect(back_at_the_wheel, || {
        format!(
            "Ada left at the wheel and came back {:?}",
            table.seats[last].activity()
        )
    })?;

    Ok(SessionReport {
        second_name,
        wrong_version_words,
        lines_passed_on,
        back_within_m,
        back_at_the_wheel,
        frames: table.frames,
    })
}

/// The last line a seat was sent, with who said it.
fn last_line(table: &Table, seat: usize) -> (String, String) {
    table
        .seats
        .get(seat)
        .and_then(|seat| seat.client.session().chat.last())
        .map(|chat| (chat.from.clone(), chat.text.clone()))
        .unwrap_or_default()
}

/// Has a seat say something and waits for it to be told `answer` alone.
fn told(table: &mut Table, seat: usize, line: &str, answer: &str) -> Result<(), String> {
    table.seats[seat].say(line);
    table
        .until(line, ANSWER_S, |table| {
            last_line(table, seat) == (String::new(), answer.to_owned())
        })
        .map(|_| ())
        .map_err(|error| format!("{error}; told {:?}", last_line(table, seat)))
}

/// Bo, in the second seat, blocks Ada, in the first: neither hears the
/// other until he lifts it.
fn check_blocking(table: &mut Table) -> Result<(), String> {
    table.run(CHAT_REST_S);
    told(
        table,
        1,
        "/block ada",
        "You and Ada no longer hear each other.",
    )?;
    table.seats[0].say("From Ada.");
    table.seats[1].say("From Bo.");
    table.run(ANSWER_S);
    let heard = (last_line(table, 0).1, last_line(table, 1).1);
    expect(
        heard == ("From Ada.".to_owned(), "From Bo.".to_owned()),
        || format!("with Ada blocked by Bo the last lines they heard were {heard:?}"),
    )?;
    told(table, 1, "/unblock ADA", "You no longer block Ada.")?;
    table.seats[0].say("Friends again.");
    table.until("Bo hearing Ada again", ANSWER_S, |table| {
        last_line(table, 1) == ("Ada".to_owned(), "Friends again.".to_owned())
    })?;
    Ok(())
}

/// Bo is made a moderator, and only then can he put a guest out and keep
/// them out; he cannot put out another moderator.
fn check_moderator(table: &mut Table) -> Result<(), String> {
    const GUEST: u64 = 15;
    let guest_in = |table: &mut Table| {
        table.sit_as("Cy", GUEST);
        table.until("Cy coming in", ANSWER_S, |table| {
            welcomed(table, 2).is_some()
        })
    };
    let guest_out = |table: &mut Table, reason: RefusalReason| {
        table.until("Cy being put out", ANSWER_S, |table| {
            refused(table, 2).is_some_and(|(given, _)| given == reason)
        })?;
        table.seats.remove(2);
        Ok::<(), String>(())
    };
    table.run(CHAT_REST_S);
    guest_in(table)?;
    told(table, 1, "/kick Cy", "Only a moderator can do that.")?;
    table.run(ANSWER_S);
    expect(refused(table, 2).is_none(), || {
        "someone who is no moderator put a guest out".to_owned()
    })?;
    ask(table, AdminRequest::Appoint("Bo".to_owned()));
    table.until("Bo being told he is a moderator", ANSWER_S, |table| {
        last_line(table, 1)
            .1
            .starts_with("You are a moderator now.")
    })?;
    table.seats[1].say("/kick cy");
    guest_out(table, RefusalReason::Kicked)?;

    // A list written out and read back, as by a server that starts again,
    // still knows him.
    let kept = table
        .server
        .world()
        .resource::<Moderators>()
        .map(|moderators| moderators.0.to_text())
        .ok_or("the server keeps no list of moderators")?;
    let read =
        ModeratorList::parse(&kept).map_err(|error| format!("the kept moderators: {error}"))?;
    table.server.world_mut().insert_resource(Moderators(read));
    guest_in(table)?;
    table.seats[1].say("/ban Cy");
    guest_out(table, RefusalReason::Banned)?;
    told(
        table,
        1,
        "/unban Cy",
        "Whoever was banned as Cy may come back.",
    )?;
    table.run(CHAT_REST_S);
    guest_in(table)?;
    ask(table, AdminRequest::Appoint("Cy".to_owned()));
    table.run(ANSWER_S);
    told(
        table,
        1,
        "/kick Cy",
        "Cy is a moderator too. Ask whoever runs the server.",
    )?;
    ask(table, AdminRequest::Dismiss("Cy".to_owned()));
    table.run(ANSWER_S);
    table.seats[1].say("/kick Cy");
    guest_out(table, RefusalReason::Kicked)
}

/// The laws of a shared world are a moderator's to change, and everybody in it hears of them.
fn check_laws(table: &mut Table) -> Result<(), String> {
    let wish = |table: &mut Table, seat: usize, percent: u32| {
        let client = &mut table.seats[seat].client;
        let mut settings = client.settings().clone();
        settings.world.gravity_percent = percent;
        client.set_settings(settings);
    };
    let pull = |table: &Table, seat: usize| {
        let nature = table.seats[seat].client.session().nature;
        (nature.pull_share() * 100.0).round() as u32
    };
    wish(table, 0, 50);
    table.until("Ada being told she may not", ANSWER_S, |table| {
        table.seats[0].client.session().notice == "Only a moderator can do that."
    })?;
    expect(pull(table, 0) == 100 && pull(table, 1) == 100, || {
        "someone who is no moderator changed the gravity for all".to_owned()
    })?;
    wish(table, 1, 50);
    table.until("everyone hearing of half the gravity", ANSWER_S, |table| {
        pull(table, 0) == 50 && pull(table, 1) == 50
    })?;
    wish(table, 1, 100);
    table.until("everyone hearing that it is as before", ANSWER_S, |table| {
        pull(table, 0) == 100 && pull(table, 1) == 100
    })?;
    Ok(())
}

/// Someone who has not joined asks the server about itself, beside one
/// that is not there: they hear its name, how full it is and how far, and
/// nobody in the session notices.
fn check_board(table: &mut Table) -> Result<(), String> {
    let members = |table: &Table| {
        table
            .server
            .world()
            .resource::<Members>()
            .map_or(0, Members::len)
    };
    let before = members(table);
    let mut net = Some(Box::new(table.hub.join()) as Box<dyn NetPort>);
    let mut board = ServerBoard::new(
        vec!["here".to_owned(), "nowhere".to_owned()],
        Box::new(move |address| match address {
            "here" => net.take().map_or(Reached::Waiting, Reached::Here),
            _ => Reached::Down("nobody is there".to_owned()),
        }),
    );
    for _ in 0..(ANSWER_S * super::RATE_HZ) as u32 {
        table.run(1.0 / super::RATE_HZ);
        board.poll(1.0 / super::RATE_HZ);
    }
    let lines = board.lines();
    let full = format!("{before} of {HOLDS} players");
    expect(
        lines.len() == 3
            && lines[1].starts_with("1 here: ")
            && lines[1].contains(&full)
            && lines[2] == "2 nowhere: cannot be reached: nobody is there",
        || format!("with {before} in the session the board says {lines:?}"),
    )?;
    let took_ms: f64 = lines[1]
        .rsplit(", ")
        .next()
        .and_then(|took| took.strip_suffix(" ms")?.parse().ok())
        .ok_or_else(|| format!("no delay is told: {lines:?}"))?;
    let round_trip_ms = DELAY_SECONDS * 2.0 * 1000.0;
    expect((took_ms - round_trip_ms).abs() < 100.0, || {
        format!("a round trip of {round_trip_ms:.0} ms was told as {took_ms:.0}")
    })?;
    expect(
        board.choose(1) == Some("here")
            && [0, 2, 3]
                .into_iter()
                .all(|number| board.choose(number).is_none()),
        || "the board offers the wrong servers".to_owned(),
    )?;
    expect(members(table) == before, || {
        "asking about the server counted as joining it".to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn players_join_by_name_talk_come_back_and_are_put_out() {
        let report = check_session(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.second_name, "Ada 2");
        assert_eq!(report.lines_passed_on, 5);
    }
}
