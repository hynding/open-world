//! The headless check of sleeping: the hours go by in the player's own house, everybody has
//! to be asleep for it, and where the clock is held nobody sleeps.

use super::home::at_the_door_as;
use super::strike::resource;
use super::together::{Table, table_on};
use super::town::{choice_for, choose};
use super::{Coast, Session, expect, lock};
use crate::play::{FixtureWatch, HallWatch, SleepWatch};
use ow_built::Hall;
use ow_math::Transform;
use ow_null::NullPhysics;
use ow_session::{Appearance, PlayerActivity, PlayerStatus};

/// The number of seconds in an hour.
const HOUR_S: f64 = 3_600.0;

/// Buys the house on the made-up street an hour before midnight, and goes to bed there so many
/// seconds later. Its rooms are laid out a moment after it is bought.
fn in_bed_after(seconds: f64) -> Result<(Session, PlayerStatus), String> {
    let physics = Box::new(NullPhysics::new());
    let (mut session, _) = at_the_door_as(physics, Coast::with_town()?, None, true, |config| {
        let _ = config.rules.set("time.fixed_hour", -1.0);
        config.set_local_hour(23.0);
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2)?;
    let line = choice_for(&session.status(), "Buy it")?;
    choose(&mut session, line)?;
    session.run("looking round the rooms", seconds)?;
    let line = choice_for(&session.status(), "Sleep until 08:00")?;
    let before = choose(&mut session, line)?;
    expect(
        before.activity == PlayerActivity::Sleeping && before.panel.is_empty(),
        || format!("the player does not sleep: {before:?}"),
    )?;
    Ok((session, before))
}

fn in_bed() -> Result<(Session, PlayerStatus), String> {
    in_bed_after(0.1)
}

/// The hours that went by between two moments of the world.
fn hours_between(before: &PlayerStatus, after: &PlayerStatus) -> f64 {
    (after.world_seconds - before.world_seconds) / HOUR_S
}

#[test]
fn the_night_goes_by_while_the_player_sleeps_at_home() {
    let (mut session, before) = in_bed().unwrap();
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
    assert!((8.9..9.1).contains(&hours), "{hours} hours");
    assert!(
        after.prompt.starts_with("Good morning! It is 08:00"),
        "{after:?}"
    );
    assert!(after.health > 0.99);
    let watch: SleepWatch = resource(&session);
    assert_eq!((watch.asleep, watch.nights), (0, 1));
}

#[test]
fn whoever_sleeps_at_home_is_seen_lying_on_their_bed() {
    let (mut session, _) = in_bed_after(2.5).unwrap();
    session.run("lying down", 0.3).unwrap();
    let beside = resource::<FixtureWatch>(&session).beds[0].to_ecef();
    let up = beside.normalize_or(ow_math::DVec3::Y).as_vec3();
    // Where a person's head is over the middle of them, as a share of their length, and how
    // far off the way to the bed they are, in metres.
    let nearest = |session: &Session| {
        let world = session.simulation.server().unwrap().world();
        world
            .iter::<Appearance>()
            .filter(|(_, looks)| {
                matches!(looks, Appearance::Figure { size, .. } if size.y > 1.4 && size.x < 1.0)
            })
            .filter_map(|(entity, _)| world.get::<Transform>(entity))
            .map(|it| {
                let head = it.rotation.rotate(ow_math::Vec3::Y).dot(up);
                (it.translation.distance(beside), head)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    };
    let (away_m, head) = nearest(&session);
    assert!(away_m < 2.0 && head.abs() < 0.05, "{away_m} m off, {head}");
    session.set(|input| input.use_presses += 1);
    session.run("getting up", 0.5).unwrap();
    let head = nearest(&session).1;
    assert!(head > 0.95 || nearest(&session).0 > 2.0, "{head}");
}

#[test]
fn whoever_gets_up_early_loses_no_hours() {
    let (mut session, before) = in_bed().unwrap();
    session.set(|input| input.use_presses += 1);
    session.run("getting up", 0.3).unwrap();
    let after = session.status();
    assert_eq!(after.activity, PlayerActivity::OnFoot);
    session.run("being up", 5.0).unwrap();
    assert!(hours_between(&before, &session.status()) < 0.1);
}

#[test]
fn where_the_clock_is_held_nobody_is_offered_to_sleep() {
    let physics = Box::new(NullPhysics::new());
    let coast = Coast::with_town().unwrap();
    let (mut session, _) = at_the_door_as(physics, coast, None, true, |config| {
        let _ = config.rules.set("time.fixed_hour", 23.0);
    })
    .unwrap();
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2).unwrap();
    let line = choice_for(&session.status(), "Buy it").unwrap();
    let bought = choose(&mut session, line).unwrap();
    assert!(choice_for(&bought, "Rest").is_ok(), "{bought:?}");
    assert!(choice_for(&bought, "Sleep until").is_err(), "{bought:?}");
}

#[test]
fn whoever_sleeps_the_day_wakes_in_the_evening() {
    let physics = Box::new(NullPhysics::new());
    let coast = Coast::with_town().unwrap();
    let (mut session, _) = at_the_door_as(physics, coast, None, true, |config| {
        let _ = config.rules.set("time.fixed_hour", -1.0);
        config.set_local_hour(10.0);
    })
    .unwrap();
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2).unwrap();
    let line = choice_for(&session.status(), "Buy it").unwrap();
    let bought = choose(&mut session, line).unwrap();
    let line = choice_for(&bought, "Sleep until 19:00").unwrap();
    let before = choose(&mut session, line).unwrap();
    session
        .until("waking", 10.0, |m| m.activity == PlayerActivity::OnFoot)
        .unwrap();
    let after = session.status();
    let hours = hours_between(&before, &after);
    assert!((8.9..9.1).contains(&hours), "{hours} hours");
    assert!(
        after
            .prompt
            .starts_with("You wake as good as new. It is 19:00"),
        "{after:?}"
    );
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
            (9.9..10.1).contains(&hours_between(&before, &after)),
            "{after:?}"
        );
    }
}
