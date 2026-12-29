//! The headless check of playing with friends.
//!
//! A session only the invited may join, on a slow in-process network. One with
//! no invitation is refused. One with the invitation of a friend starts beside
//! them, and the two know where the other is until one of them hides. What one
//! marks and says to the group reaches the other, and nobody else. Someone
//! from outside is asked into the group, goes in, and takes a cab to a friend.
//! An invitation that was made anew lets nobody in any more.

use super::together::{DELAY_SECONDS, Table, table};
use super::{expect, lock};
use crate::{HouseInvitation, SECRETS_KEPT, Secrets};
use ow_port_net::Delivery;
use ow_port_physics::PhysicsPort;
use ow_session::{GroupAsk, GroupNews, GroupPlace, RefusalReason, invitation_of};

/// How long a message, the server's next word on groups and its way back may
/// take, in seconds.
const ANSWER_S: f64 = 4.0 * DELAY_SECONDS + 2.0;
/// How long a player may take to stand in the world, in seconds.
const STAND_S: f64 = 30.0;
/// How far the first player walks before a friend comes to them, in metres.
const WALKS_M: f64 = 60.0;
/// How near a friend somebody is put, in metres.
const BESIDE_M: f64 = 12.0;
/// How long a cab may take, in seconds.
const CAB_S: f64 = 120.0;

/// What the check of friends in a session measured.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendsReport {
    /// What the player with no invitation was told.
    pub uninvited_words: String,
    /// How far from a friend the one with their invitation started, in metres.
    pub started_within_m: f64,
    /// How far from a friend the cab set a player down, in metres.
    pub cab_within_m: f64,
    /// What the ride cost, in cents.
    pub fare_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

fn group(table: &Table, seat: usize) -> &GroupNews {
    &table.seats[seat].client.session().group
}

fn ask(table: &mut Table, seat: usize, ask: &GroupAsk) {
    let ports = table.seats[seat].client.ports_mut();
    let _ = ports.net.broadcast(Delivery::ReliableOrdered, ask.encode());
}

/// Whether the player in a seat knows where the friend of this name is.
fn knows(table: &Table, seat: usize, name: &str) -> bool {
    let mut members = group(table, seat).members.iter();
    members.any(|member| member.name == name && member.at.is_some())
}

/// How far apart two players are, as their own screens have them, in metres.
fn apart_m(table: &Table, seats: (usize, usize)) -> Option<f64> {
    let (a, b) = (
        table.seats[seats.0].own(&table.frame)?,
        table.seats[seats.1].own(&table.frame)?,
    );
    Some((a.0 - b.0).hypot(a.1 - b.1))
}

fn money_cents(table: &Table, seat: usize) -> i64 {
    let shared = lock(&table.seats[seat].shared);
    shared
        .status
        .as_ref()
        .map_or(0, |status| status.money_cents)
}

fn is_told(table: &Table, seat: usize, text: &str) -> bool {
    let mut chat = table.seats[seat].client.session().chat.iter();
    chat.any(|said| said.text == text && said.to_group)
}

/// Runs the session on the adapter `physics` makes and reports how it went, or
/// says what went wrong.
pub fn check_friends(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FriendsReport, String> {
    let mut table = table(physics(), |config| {
        let _ = config.rules.set("session.invited_only", 1.0);
        let _ = config.rules.set("cab.comes_after_s", 2.0);
    })?;
    // A host has numbers nobody can guess; a check needs the same every time.
    let house = invitation_of(7);
    let world = table.server.world_mut();
    world.insert_resource(Secrets(
        (1..=SECRETS_KEPT as u128)
            .map(|number| number.wrapping_mul(0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835))
            .collect(),
    ));
    world.insert_resource(HouseInvitation(house.clone()));

    // One with no invitation is refused and told why.
    table.sit_as("Eve", 21);
    table.until("Eve being refused", ANSWER_S, |table| {
        table.seats[0].client.session().refusal.is_some()
    })?;
    let refusal = table.seats[0].client.session().refusal.clone();
    let refusal = refusal.ok_or("no refusal")?;
    expect(refusal.reason == RefusalReason::Uninvited, || {
        format!("Eve was refused oddly: {refusal:?}")
    })?;
    table.leave(0);

    // Ada comes with the host's invitation, leaves the host's group for one of
    // her own, and walks off.
    table.sit_as("Ada", 22);
    table.seats[0].client.set_invitation(&house);
    table.until("Ada standing in the world", STAND_S, |table| {
        table.everyone_sees(0) && !group(table, 0).invitation.is_empty()
    })?;
    ask(&mut table, 0, &GroupAsk::Leave);
    let start = table.seats[0].own(&table.frame).ok_or("Ada is nowhere")?;
    lock(&table.seats[0].shared).input.forward = 1.0;
    table.until("Ada walking off", 60.0, |table| {
        table.seats[0]
            .own(&table.frame)
            .is_some_and(|own| (own.0 - start.0).hypot(own.1 - start.1) >= WALKS_M)
    })?;
    lock(&table.seats[0].shared).input.forward = 0.0;
    table.run(1.0);

    // Bo comes with Ada's own invitation and starts beside her.
    let hers = group(&table, 0).invitation.clone();
    expect(hers != house, || {
        "Ada gives out the host's invitation".to_owned()
    })?;
    table.sit_as("Bo", 23);
    table.seats[1].client.set_invitation(&hers);
    table.until("Bo standing beside Ada", STAND_S, |table| {
        table.everyone_sees(1) && apart_m(table, (0, 1)).is_some_and(|m| m < BESIDE_M)
    })?;
    let started_within_m = apart_m(&table, (0, 1)).ok_or("someone is nowhere")?;
    table.until("the two knowing where the other is", ANSWER_S, |table| {
        knows(table, 0, "Bo") && knows(table, 1, "Ada")
    })?;

    // Cy comes with the host's invitation: into the session, not into the group.
    table.sit_as("Cy", 24);
    table.seats[2].client.set_invitation(&house);
    table.until("Cy standing where players start", STAND_S, |table| {
        let own = table.seats[2].own(&table.frame);
        own.is_some_and(|own| (own.0 - start.0).hypot(own.1 - start.1) < BESIDE_M)
            && !group(table, 2).invitation.is_empty()
    })?;
    let corner = lock(&table.seats[1].shared)
        .followed
        .ok_or("Bo is nowhere")?;
    let place = GroupPlace {
        latitude_rad: corner.latitude_rad,
        longitude_rad: corner.longitude_rad,
        height_m: 5.0,
    };
    ask(&mut table, 1, &GroupAsk::Mark(Some(place)));
    table.seats[0].say("/g over here");
    table.until(
        "the group hearing of a mark and a word",
        ANSWER_S,
        |table| {
            let marks = &group(table, 0).marks;
            marks.len() == 1
                && marks[0].by == "Bo"
                && marks[0].at == place
                && is_told(table, 1, "over here")
        },
    )?;
    table.run(1.0);
    let outside = group(&table, 2);
    expect(
        outside.members.is_empty() && outside.marks.is_empty() && !is_told(&table, 2, "over here"),
        || format!("Cy was told of a group that is not theirs: {outside:?}"),
    )?;

    // Bo hides, and is known no more; and shows himself again.
    ask(&mut table, 1, &GroupAsk::Hide(true));
    table.until("Bo hiding", ANSWER_S, |table| {
        group(table, 1).hides && group(table, 0).members.len() == 1 && !knows(table, 0, "Bo")
    })?;
    ask(&mut table, 1, &GroupAsk::Hide(false));

    // Cy is asked in, goes in, and takes a cab to Ada.
    ask(&mut table, 2, &GroupAsk::Join("Ada".to_owned()));
    table.run(ANSWER_S);
    expect(group(&table, 2).members.is_empty(), || {
        "Cy went into a group without being asked".to_owned()
    })?;
    ask(&mut table, 0, &GroupAsk::Invite("Cy".to_owned()));
    table.until("Cy being asked", ANSWER_S, |table| {
        group(table, 2).asked_by == ["Ada"]
    })?;
    ask(&mut table, 2, &GroupAsk::Join("Ada".to_owned()));
    table.until("Cy knowing where both are", ANSWER_S, |table| {
        knows(table, 2, "Ada") && knows(table, 2, "Bo")
    })?;
    let before_cents = money_cents(&table, 2);
    ask(&mut table, 2, &GroupAsk::GoTo("Ada".to_owned()));
    table.until("the cab setting Cy down beside Ada", CAB_S, |table| {
        apart_m(table, (2, 0)).is_some_and(|m| m < BESIDE_M) && money_cents(table, 2) < before_cents
    })?;
    let cab_within_m = apart_m(&table, (2, 0)).ok_or("someone is nowhere")?;
    let fare_cents = before_cents - money_cents(&table, 2);

    // A new invitation makes the old one good for nothing.
    ask(&mut table, 0, &GroupAsk::Renew);
    table.until("Ada's new invitation", ANSWER_S, |table| {
        group(table, 0).invitation != hers
    })?;
    table.sit_as("Dee", 25);
    table.seats[3].client.set_invitation(&hers);
    table.until("Dee being refused", ANSWER_S, |table| {
        table.seats[3].client.session().refusal.is_some()
    })?;
    table.leave(3);

    // Whoever leaves the group is told no more of it, nor it of them.
    ask(&mut table, 1, &GroupAsk::Leave);
    table.until("Bo leaving the group", ANSWER_S, |table| {
        group(table, 1).members.is_empty()
            && !knows(table, 0, "Bo")
            && group(table, 0).members.len() == 1
    })?;
    Ok(FriendsReport {
        uninvited_words: refusal.words,
        started_within_m,
        cab_within_m,
        fare_cents,
        frames: table.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn friends_come_by_invitation_find_each_other_and_keep_to_themselves() {
        let report = check_friends(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.uninvited_words.contains("invitation"));
        assert!(report.fare_cents > 0);
    }
}
