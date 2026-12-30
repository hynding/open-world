//! The headless check of sleeping: the hours go by in the player's own house, everybody has
//! to be asleep for it, and a clock that is held stays where it is.

use super::home::at_the_door_as;
use super::strike::resource;
use super::together::{Table, table_on};
use super::town::{choice_for, choose};
use super::{Coast, Session, expect, lock};
use crate::play::{HallWatch, SleepWatch};
use ow_built::Hall;
use ow_null::NullPhysics;
use ow_session::{PlayerActivity, PlayerStatus};

/// The number of seconds in an hour.
const HOUR_S: f64 = 3_600.0;

/// Buys the house on the made-up street an hour before midnight, and goes to bed there.
fn in_bed(held: bool) -> Result<(Session, PlayerStatus), String> {
    let physics = Box::new(NullPhysics::new());
    let (mut session, _) = at_the_door_as(physics, Coast::with_town()?, None, 1.0, |config| {
        let _ = config
            .rules
            .set("time.fixed_hour", if held { 23.0 } else { -1.0 });
        config.set_local_hour(23.0);
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2)?;
    let line = choice_for(&session.status(), "Buy it")?;
    let bought = choose(&mut session, line)?;
    let line = choice_for(&bought, "Sleep until 07:00")?;
    let before = choose(&mut session, line)?;
    expect(
        before.activity == PlayerActivity::Sleeping && before.panel.is_empty(),
        || format!("the player does not sleep: {before:?}"),
    )?;
    Ok((session, before))
}

/// The hours that went by between two moments of the world.
fn hours_between(before: &PlayerStatus, after: &PlayerStatus) -> f64 {
    (after.world_seconds - before.world_seconds) / HOUR_S
}

#[test]
fn the_night_goes_by_while_the_player_sleeps_at_home() {
    let (mut session, before) = in_bed(false).unwrap();
    // Nothing they press but the use control does anything.
    session.set(|input| {
        input.forward = 1.0;
        input.bag_presses += 1;
    });
    session.run("sleeping", 1.0).unwrap();
    assert!(session.status().panel.is_empty());
    session.set(|input| input.forward = 0.0);
    session
        .until("waking", 10.0, |m| m.activity == PlayerActivity::OnFoot)
        .unwrap();
    let after = session.status();
    let hours = hours_between(&before, &after);
    assert!((7.9..8.1).contains(&hours), "{hours} hours");
    assert!(
        after
            .prompt
            .starts_with("You wake as good as new. It is 07:00"),
        "{after:?}"
    );
    assert!(after.health > 0.99);
    let watch: SleepWatch = resource(&session);
    assert_eq!((watch.asleep, watch.nights), (0, 1));
}

#[test]
fn whoever_gets_up_early_loses_no_hours() {
    let (mut session, before) = in_bed(false).unwrap();
    session.set(|input| input.use_presses += 1);
    session.run("getting up", 0.3).unwrap();
    let after = session.status();
    assert_eq!(after.activity, PlayerActivity::OnFoot);
    session.run("being up", 5.0).unwrap();
    assert!(hours_between(&before, &session.status()) < 0.1);
}

#[test]
fn a_clock_that_is_held_stays_where_it_is() {
    let (mut session, before) = in_bed(true).unwrap();
    session
        .until("waking", 10.0, |m| m.activity == PlayerActivity::OnFoot)
        .unwrap();
    assert!(hours_between(&before, &session.status()).abs() < 1e-6);
}

/// Walks the player of a seat to a place, in metres east and north of the start.
fn walks(table: &mut Table, seat: usize, to: (f64, f64)) -> Result<(), String> {
    let frame = table.frame;
    table.until("walking to the desk", 40.0, |table| {
        let seat = &table.seats[seat];
        let Some(at) = seat.own(&frame) else {
            return false;
        };
        let (east, north) = (to.0 - at.0, to.1 - at.1);
        let there = east.hypot(north) < 0.4;
        let mut shared = lock(&seat.shared);
        shared.input.heading_rad = east.atan2(north) as f32;
        shared.input.forward = if there { 0.0 } else { 1.0 };
        there
    })?;
    table.run(0.5);
    Ok(())
}

fn status_of(table: &Table, seat: usize) -> PlayerStatus {
    lock(&table.seats[seat].shared).status.clone().unwrap()
}

#[test]
fn the_hours_go_by_once_everybody_is_asleep() {
    let mut coast = Coast::new().unwrap();
    coast.hall_north_m = Some((34.0, Hall::Hotel));
    let physics = Box::new(NullPhysics::new());
    let mut table = table_on(&coast, physics, |config| {
        config.set_local_hour(22.0);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
            ("halls.seats_taken", 0.0),
            ("economy.starting_money", 1_000.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })
    .unwrap();
    for _ in 0..2 {
        table.sit();
    }
    table
        .until("both on their feet", 20.0, |table| {
            let up = |seat: &super::together::Seat| seat.activity() == Some(PlayerActivity::OnFoot);
            table.seats.iter().all(up)
        })
        .unwrap();
    table.run(2.0);
    let before = status_of(&table, 0);
    for seat in 0..2 {
        // Whoever came first makes room at the desk by lying down.
        let watch = table
            .server
            .world()
            .resource::<HallWatch>()
            .cloned()
            .unwrap();
        let (_, door, desk) = watch.near[0];
        for place in [door, desk.unwrap()] {
            let local = table.frame.to_local(place.to_ecef());
            walks(&mut table, seat, (local.x, -local.z)).unwrap();
        }
        lock(&table.seats[seat].shared).input.use_presses += 1;
        table.run(1.0);
        let offer = status_of(&table, seat);
        assert!(
            choice_for(&offer, "Take a room and sleep").is_ok(),
            "{offer:?}"
        );
        {
            let mut shared = lock(&table.seats[seat].shared);
            shared.input.choice = 1;
            shared.input.choice_presses += 1;
        }
        table.run(5.0);
        if seat == 0 {
            // The other one is up.
            let waits = status_of(&table, 0);
            assert_eq!(waits.activity, PlayerActivity::Sleeping);
            assert!(
                waits.prompt.contains("once everyone is asleep"),
                "{waits:?}"
            );
            assert!(hours_between(&before, &waits) < 0.1);
        }
    }
    table.run(2.0);
    for seat in 0..2 {
        let after = status_of(&table, seat);
        assert_eq!(after.activity, PlayerActivity::OnFoot);
        assert!(
            (8.9..9.1).contains(&hours_between(&before, &after)),
            "{after:?}"
        );
    }
}
