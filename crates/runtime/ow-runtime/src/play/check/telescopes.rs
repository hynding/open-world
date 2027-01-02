//! Somebody puts a coin in a telescope, turns it, is let look until the time is up, and may
//! step back before.

use super::strike::resource;
use super::{Coast, Session};
use crate::play::{PlacedTelescope, PlayConfig, TelescopeWatch};
use ow_session::PlayerActivity;

/// How long a telescope stays open here, in seconds.
const OPEN_S: f64 = 4.0;

fn session() -> Session {
    session_with(|_| {})
}

fn session_with(more: impl FnOnce(&mut PlayConfig)) -> Session {
    let coast = Coast::new().unwrap();
    let place = coast.place(0.0, 1.0);
    let mut session = Session::start(Box::new(ow_null::NullPhysics::new()), coast, |config| {
        config.telescopes = vec![PlacedTelescope {
            at: place,
            faces_rad: 0.0,
            deck_m: None,
        }];
        config.heading_rad = 0.0;
        let _ = config.rules.set("economy.telescope_open_s", OPEN_S);
        let _ = config.rules.set("time.fixed_hour", 13.0);
        more(config);
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |moment| {
            moment.activity == PlayerActivity::OnFoot
        })
        .unwrap();
    session.run("the telescope being set up", 0.5).unwrap();
    session
}

#[test]
fn a_coin_opens_a_telescope_for_a_while() {
    let mut session = session();
    let before = session.status();
    assert_eq!(before.prompt, "Press E to look through for $1.00");
    assert!(!before.looks_through);
    session.set(|input| input.use_presses += 1);
    session.run("looking", 1.5).unwrap();
    let looks = session.status();
    assert!(looks.looks_through);
    assert_eq!(looks.money_cents, before.money_cents - 100);
    assert_eq!(looks.prompt, "Move to step back. 0:03 left");
    assert_eq!(resource::<TelescopeWatch>(&session).looking, 1);
    // Turned to the east, they stand to the west of it.
    session.set(|input| input.heading_rad = std::f32::consts::FRAC_PI_2);
    let turned = session.run("turning it", 0.2).unwrap();
    assert!(turned.east_m < -0.4, "{turned:?}");
    session.run("the time running out", OPEN_S).unwrap();
    let after = session.status();
    assert!(!after.looks_through);
    assert_eq!(after.money_cents, before.money_cents - 100);
}

#[test]
fn a_step_leaves_a_telescope() {
    let mut session = session();
    session.set(|input| input.use_presses += 1);
    session.run("looking", 0.5).unwrap();
    assert!(session.status().looks_through);
    session.set(|input| input.forward = -1.0);
    session.run("stepping back", 0.5).unwrap();
    assert!(!session.status().looks_through);
    assert_eq!(resource::<TelescopeWatch>(&session).looking, 0);
}

#[test]
fn binoculars_are_raised_and_lowered_without_a_coin() {
    let mut session = session_with(|config| {
        config.telescopes.clear();
        config.carries = vec![("binoculars".to_owned(), 1)];
        let _ = config.rules.set("economy.starter_gear", 0.0);
    });
    let before = session.status().money_cents;
    assert!(!session.status().looks_through);
    session.set(|input| input.strike_presses += 1);
    session.run("raising them", 0.5).unwrap();
    assert!(session.status().looks_through);
    assert_eq!(resource::<TelescopeWatch>(&session).with_binoculars, 1);
    session.run("looking on", OPEN_S + 2.0).unwrap();
    assert!(session.status().looks_through, "they stay up");
    session.set(|input| input.strike_presses += 1);
    session.run("lowering them", 0.5).unwrap();
    assert!(!session.status().looks_through);
    session.set(|input| input.strike_presses += 1);
    session.run("raising them again", 0.5).unwrap();
    assert!(session.status().looks_through);
    session.set(|input| input.forward = 1.0);
    session.run("walking off", 0.5).unwrap();
    let after = session.status();
    assert!(!after.looks_through);
    assert_eq!(after.money_cents, before);
}
