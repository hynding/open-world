//! The headless check of the alarms of buildings: one rings when somebody breaks into a shop at
//! night, and another when something burns by a hall that people are in.

use super::equipment::from_bag;
use super::halls::at_the_desk;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session};
use crate::play::{BellKind, BellWatch, GoOff, HallWatch, LawWatch};
use ow_built::Hall;
use ow_null::NullPhysics;
use ow_session::PlayerActivity;

/// Knocks a hole in the wall of the shop in the middle of the night, with nobody about.
fn break_in(alarms: f64) -> Session {
    let physics = Box::new(NullPhysics::new());
    let mut session = Session::start(physics, Coast::with_town().unwrap(), |config| {
        config.carries = vec![("sledgehammer".to_owned(), 1)];
        for (rule, value) in [
            ("economy.starter_gear", 0.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("time.fixed_hour", 3.5),
            ("bells.enabled", alarms),
            ("bells.shop_share", 1.0),
            ("bells.rings_s", 6.0),
        ] {
            config.rules.set(rule, value).unwrap();
        }
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })
        .unwrap();
    let wall_north_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    let at = (SHOP_EAST_M + 3.6, wall_north_m - 1.3);
    walk_to(&mut session, "walking to the shop", at, 0.4, 60.0).unwrap();
    session.run("standing by its wall", 1.0).unwrap();
    let told = from_bag(&mut session, "Sledgehammer", false).unwrap();
    assert!(told.panel[1].contains("knocked through"), "{told:?}");
    session.run("listening", 1.0).unwrap();
    session
}

#[test]
fn an_alarm_tells_the_police_what_nobody_saw() {
    let mut session = break_in(1.0);
    let bells: BellWatch = resource(&session);
    assert_eq!(bells.rang, (1, 0));
    assert_eq!(bells.ringing.len(), 1);
    assert_eq!(bells.ringing[0].0, BellKind::Burglar);
    assert_eq!(resource::<LawWatch>(&session).unseen, 0);
    session.run("the bell ringing out", 6.5).unwrap();
    assert!(resource::<BellWatch>(&session).ringing.is_empty());

    let session = break_in(0.0);
    assert_eq!(resource::<BellWatch>(&session).rang, (0, 0));
    assert_eq!(resource::<LawWatch>(&session).unseen, 1);
}

#[test]
fn everybody_goes_out_of_a_hall_when_its_fire_alarm_rings() {
    let mut session = at_the_desk(Box::new(NullPhysics::new()), Hall::Clinic).unwrap();
    let before: HallWatch = resource(&session);
    assert_eq!(before.working, 1);
    // Far enough for nobody to be hurt.
    let at = session.coast.place(60.0, 34.0);
    session
        .simulation
        .server_mut()
        .unwrap()
        .world_mut()
        .insert_resource(GoOff {
            place: at,
            energy_j: 1.0e6,
        });
    session.run("the alarm going off", 2.0).unwrap();
    let bells: BellWatch = resource(&session);
    assert_eq!(bells.rang, (0, 1), "{bells:?}");
    assert!(bells.went_out >= 1, "{bells:?}");
    let empty: HallWatch = resource(&session);
    assert_eq!((empty.working, empty.sitting), (0, 0));
    assert!(session.status().prompt.contains("fire alarm"));
    // They come back once it is quiet.
    session.run("the alarm ringing out", 27.0).unwrap();
    let after: HallWatch = resource(&session);
    assert_eq!(after.working, 1, "{after:?}");
    assert!(resource::<BellWatch>(&session).ringing.is_empty());
}
