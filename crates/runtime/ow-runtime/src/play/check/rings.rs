//! Somebody of the town swings along a row of rings, and a player takes hold of the first
//! one, swings to the last without touching the ground, and drops off a ring.

use super::strike::resource;
use super::{Coast, Session};
use crate::play::{PlacedRings, RingsWatch};
use ow_session::{PlayerActivity, StandIn};

/// Stands `north_m` metres north of the middle of a row that runs north.
fn session(used_share: f64, north_m: f64) -> Session {
    let coast = Coast::new().unwrap();
    let middle = coast.place(0.0, -north_m);
    let mut session = Session::start(Box::new(ow_null::NullPhysics::new()), coast, |config| {
        config.rings = vec![PlacedRings {
            at: middle,
            along_rad: 0.0,
        }];
        config.heading_rad = 0.0;
        let _ = config.rules.set("rings.used_share", used_share);
        let _ = config.rules.set("rings.rests_least_s", 1.0);
        let _ = config.rules.set("time.fixed_hour", 13.0);
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |moment| {
            moment.activity == PlayerActivity::OnFoot
        })
        .unwrap();
    session.run("the rings being set up", 1.0).unwrap();
    session
}

/// How far the first ring is from the middle of the row, in metres.
const FIRST_M: f64 = -(ow_games::RINGS as f64 - 1.0) * 0.5 * ow_games::RINGS_APART_M;

#[test]
fn a_player_swings_along_the_whole_row() {
    let mut session = session(0.0, FIRST_M);
    assert_eq!(session.status().prompt, "Press E to take hold of the ring");
    session.set(|input| input.use_presses += 1);
    let hangs = session.run("taking hold", 0.5).unwrap();
    assert_eq!(hangs.activity, PlayerActivity::OnRings);
    assert_eq!(hangs.figure, Some(StandIn::OnRings));
    session.set(|input| input.forward = 1.0);
    let swings = session.run("swinging", 10.0).unwrap();
    assert!(swings.north_m - hangs.north_m > 1.5, "{swings:?}");
    let watch: RingsWatch = resource(&session);
    assert!(watch.rows[0].1.iter().any(|angle| angle.abs() > 0.05));
    for _ in 0..40 {
        session.run("going on", 1.0).unwrap();
        if resource::<RingsWatch>(&session).whole_rows > 0 {
            break;
        }
    }
    let there = session.run("at the other end", 0.1).unwrap();
    assert_eq!(resource::<RingsWatch>(&session).whole_rows, 1);
    let went_m = there.north_m - hangs.north_m;
    assert!((went_m + 2.0 * FIRST_M).abs() < 3.0, "{went_m}");
    assert_eq!(session.status().prompt, "All 10 rings in one go!");
    // A jump lets go.
    session.set(|input| input.jump = true);
    session.run("letting go", 0.1).unwrap();
    session.set(|input| (input.jump, input.forward) = (false, 0.0));
    let down = session.run("landing", 2.0).unwrap();
    assert_eq!(down.activity, PlayerActivity::OnFoot);
    assert_eq!(down.figure, Some(StandIn::Person));
}

#[test]
fn people_of_the_town_swing_too() {
    let mut session = session(1.0, 30.0);
    session.run("somebody swinging", 30.0).unwrap();
    let watch: RingsWatch = resource(&session);
    assert!(watch.taken_by_town >= 5, "{watch:?}");
    assert_eq!(watch.whole_rows, 0);
}
