//! The headless check of keeping order on a server: a player who is reported, one who watches
//! instead of playing, and a place where nobody can be harmed.
//!
//! Ada, Bo and Cy share a session. Bo strikes Ada, who loses health by it, until Cy, who is made
//! a moderator, has nobody harmed where they stand. Ada reports Bo, and Cy is told with what Bo
//! said last and settles it. Then Cy watches Bo: nobody sees Cy any more, Cy's view goes where Bo
//! goes, and nothing of what is Bo's alone is told. Afterwards Cy plays on from where they were.

use super::together::{DELAY_SECONDS, Table, table};
use super::{expect, lock};
use crate::{AdminRequest, AdminRequests, Reports, Watchers};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long the check allows for a message to go and its answer to come back, in seconds.
const ANSWER_S: f64 = 4.0 * DELAY_SECONDS + 1.0;
/// How near Bo goes to Ada to strike her, in metres.
const STRIKES_FROM_M: f64 = 1.0;

/// What the check of keeping order measured.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderReport {
    /// The share of her health Ada lost by Bo's blows before the place was safe.
    pub lost_share: f64,
    /// The same by as many once it was.
    pub lost_safe_share: f64,
    /// What the moderator was told of the report.
    pub told: String,
    /// How far from where they left the one who had watched played on, in metres.
    pub back_within_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn heard(table: &Table, seat: usize, words: &str) -> bool {
    let session = table.seats[seat].client.session();
    session
        .chat
        .iter()
        .any(|chat| chat.from.is_empty() && chat.text.contains(words))
}

fn health(table: &Table, seat: usize) -> f64 {
    let shared = lock(&table.seats[seat].shared);
    let status = shared.status.as_ref();
    status.map_or(0.0, |status| f64::from(status.health))
}

/// Bo strikes at Ada for some seconds. Returns the share of her health that cost.
fn bo_strikes(table: &mut Table) -> f64 {
    let before = health(table, 0);
    for _ in 0..8 {
        lock(&table.seats[1].shared).input.strike_presses += 1;
        table.run(0.7);
    }
    table.run(ANSWER_S);
    before - health(table, 0)
}

/// Has three players keep order on the adapter `physics` makes, and reports how it went or what
/// went wrong.
pub fn check_order(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<OrderReport, String> {
    let mut table = table(physics(), |config| {
        for (rule, value) in [
            ("strike.players", 1.0),
            // Nobody goes down by these.
            ("strike.harm", 0.02),
            ("session.watching", 2.0),
            ("session.max_players", 3.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    for (name, token) in [("Ada", 11), ("Bo", 12), ("Cy", 13)] {
        table.sit_as(name, token);
        table.run(ANSWER_S);
    }
    table.until("three standing in the world", 30.0, |table| {
        table.everyone_sees(2)
    })?;
    table
        .server
        .world_mut()
        .insert_resource(AdminRequests(vec![AdminRequest::Appoint("Cy".to_owned())]));
    table.until("Cy being a moderator", ANSWER_S, |table| {
        heard(table, 2, "You are a moderator now")
    })?;

    // Bo stands behind Ada and goes up to her.
    lock(&table.seats[1].shared).input.forward = 1.0;
    table.until("Bo being by Ada", 10.0, |table| {
        let (ada, bo) = (
            table.seats[0].own(&table.frame),
            table.seats[1].own(&table.frame),
        );
        ada.zip(bo)
            .is_some_and(|(ada, bo)| (ada.0 - bo.0).hypot(ada.1 - bo.1) < STRIKES_FROM_M)
    })?;
    lock(&table.seats[1].shared).input.forward = 0.0;
    table.run(0.5);
    let lost_share = bo_strikes(&mut table);
    expect(lost_share > 0.01, || {
        format!("eight blows cost Ada {lost_share:.3} of her health")
    })?;
    // Only a moderator may say where nobody is harmed.
    table.seats[1].say("/safe 50 The square");
    table.until("Bo being told that is not his", ANSWER_S, |table| {
        heard(table, 1, "Only a moderator")
    })?;
    table.seats[2].say("/safe 50 The square");
    table.until("the place being safe", ANSWER_S, |table| {
        heard(table, 2, "Nobody can be harmed at The square")
    })?;
    let lost_safe_share = bo_strikes(&mut table);
    expect(lost_safe_share <= 0.0, || {
        format!("in a safe place blows cost Ada {lost_safe_share:.3} of her health")
    })?;

    // What Bo says goes with the report of him.
    table.seats[1].say("I will not stop");
    table.run(ANSWER_S);
    table.seats[0].say("/report bo strikes people");
    table.until("Ada being thanked", ANSWER_S, |table| {
        heard(table, 0, "Whoever keeps order here is told of Bo")
    })?;
    table.until("Cy being told", ANSWER_S, |table| {
        heard(table, 2, "Ada reports Bo")
    })?;
    let chat = &table.seats[2].client.session().chat;
    let told = chat.iter().find(|chat| chat.text.starts_with("Report "));
    let told = told.map(|chat| chat.text.clone()).unwrap_or_default();
    expect(
        told.contains("strikes people") && told.contains("I will not stop"),
        || format!("Cy was told {told:?}"),
    )?;
    table.seats[2].say("/settle 1");
    table.until("the report being settled", ANSWER_S, |table| {
        heard(table, 2, "Report 1 is settled")
    })?;
    let open = table.server.world().resource::<Reports>();
    expect(
        open.is_some_and(|reports| reports.0.open().count() == 0 && reports.0.iter().count() == 1),
        || format!("the reports were {open:?}"),
    )?;

    let back_within_m = cy_watches(&mut table)?;
    Ok(OrderReport {
        lost_share,
        lost_safe_share,
        told,
        back_within_m,
        frames: table.frames,
    })
}

/// Cy watches Bo walk off, and plays on. Returns how far from where they left, in metres.
fn cy_watches(table: &mut Table) -> Result<f64, String> {
    let left = table.seats[2].own(&table.frame).ok_or("Cy is nowhere")?;
    table.seats[2].say("/watch bo");
    table.until("Cy being gone from the world", ANSWER_S + 1.0, |table| {
        (0..2).all(|seat| lock(&table.seats[seat].shared).people.len() == 1)
    })?;
    table.until("Cy being shown Bo", ANSWER_S, |table| {
        let shared = lock(&table.seats[2].shared);
        let status = shared.status.as_ref();
        status.is_some_and(|status| status.watches == "Bo" && status.money_cents == 0)
    })?;
    // Somebody else can play meanwhile, and what Cy presses does nothing.
    table.sit_as("Di", 14);
    table.until("a fourth coming in", 30.0, |table| {
        table.seats[3].activity() == Some(PlayerActivity::OnFoot)
    })?;
    lock(&table.seats[2].shared).input.forward = 1.0;
    lock(&table.seats[2].shared).input.heading_rad = std::f32::consts::PI;
    {
        let mut shared = lock(&table.seats[1].shared);
        shared.input.heading_rad = std::f32::consts::PI;
        shared.input.forward = 1.0;
    }
    table.run(4.0);
    lock(&table.seats[1].shared).input.forward = 0.0;
    lock(&table.seats[2].shared).input.forward = 0.0;
    table.run(ANSWER_S);
    let seen = |table: &Table, seat: usize| table.seats[seat].own(&table.frame);
    let (watched, bo) = seen(table, 2).zip(seen(table, 1)).ok_or("nobody is seen")?;
    let apart_m = (watched.0 - bo.0).hypot(watched.1 - bo.1);
    expect(apart_m < 0.5 && bo.1 < left.1 - 2.0, || {
        format!("Cy's view was {apart_m:.1} m from Bo, who stood at {bo:?}")
    })?;
    // There is no room for Cy until somebody leaves.
    table.seats[2].say("/play");
    table.until("Cy being told it is full", ANSWER_S, |table| {
        heard(table, 2, "The session is full")
    })?;
    table.leave(3);
    table.run(ANSWER_S);
    table.seats[2].say("/play");
    table.until("Cy playing on", 30.0, |table| {
        let status = lock(&table.seats[2].shared).status.clone();
        status.is_some_and(|status| {
            status.watches.is_empty() && status.activity == PlayerActivity::OnFoot
        })
    })?;
    table.run(ANSWER_S);
    let back = seen(table, 2).ok_or("Cy is nowhere again")?;
    let watchers = table.server.world().resource::<Watchers>();
    expect(watchers.is_some_and(Watchers::is_empty), || {
        format!("somebody still watches: {watchers:?}")
    })?;
    let back_within_m = (left.0 - back.0).hypot(left.1 - back.1);
    expect(back_within_m < 1.0, || {
        format!("Cy played on {back_within_m:.1} m from where they left")
    })?;
    Ok(back_within_m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn order_is_kept_on_the_null_adapter() {
        let report = check_order(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.lost_share > report.lost_safe_share, "{report:?}");
    }
}
