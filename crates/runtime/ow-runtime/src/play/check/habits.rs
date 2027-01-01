//! What animals do of their own accord: pelicans plunge for fish, coyotes run after rabbits
//! that get away, and cats are about in town by day and hold their ground against one another.

use super::strike::{heard, resource};
use super::{Coast, Session};
use crate::play::WildlifeWatch;
use ow_null::NullPhysics;
use ow_session::PlayerActivity::OnFoot;
use ow_sound::NoiseKind;
use ow_wildlife::Species;

/// How often it is looked what they do, in seconds, and for how long at most.
const LOOKS_EVERY_S: f64 = 0.1;
const FOR_S: f64 = 240.0;

/// A session some metres east and north of the start of a coast in the morning.
fn morning(coast: Coast, at_m: (f64, f64), rules: &[(&str, f64)]) -> Session {
    let start = coast.place(at_m.0, at_m.1);
    let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
        config.start = start;
        for (rule, value) in [
            ("wildlife.density", 50.0),
            ("wildlife.most_animals", 150.0),
            ("time.fixed_hour", 8.0),
            ("traffic.density", 0.0),
        ] {
            config.rules.set(rule, value).unwrap();
        }
        for (rule, value) in rules {
            config.rules.set(rule, *value).unwrap();
        }
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |m| m.activity == OnFoot)
        .unwrap();
    session.run("the animals being put out", 2.0).unwrap();
    session
}

/// Watches the animals until `is_seen`, or panics.
fn wait_for(session: &mut Session, what: &str, is_seen: impl Fn(&WildlifeWatch) -> bool) {
    for _ in 0..(FOR_S / LOOKS_EVERY_S) as u32 {
        if is_seen(&resource(session)) {
            return;
        }
        session.run("watching the animals", LOOKS_EVERY_S).unwrap();
    }
    let watch: WildlifeWatch = resource(session);
    panic!("no {what} in {FOR_S} s: {watch:?}");
}

#[test]
fn pelicans_plunge_where_the_sea_is_deep() {
    let mut session = morning(Coast::new().unwrap(), (300.0, 0.0), &[]);
    wait_for(&mut session, "plunge", |watch| watch.plunges >= 3);
}

#[test]
fn a_coyote_runs_after_a_rabbit_that_gets_away() {
    let mut session = morning(
        Coast::new().unwrap(),
        (150.0, 165.0),
        &[("wildlife.quail_share", 0.5)],
    );
    wait_for(&mut session, "chase", |watch| watch.chases >= 1);
    let prey = |watch: &WildlifeWatch| {
        let is_prey = |species: Species| Species::Coyote.hunts(species);
        let all = watch.animals.iter();
        all.filter(|(species, ..)| is_prey(*species)).count()
    };
    let before = prey(&resource(&session));
    session.run("the chase", 12.0).unwrap();
    assert!(before >= 1 && prey(&resource(&session)) >= before);
}

#[test]
fn there_are_cats_in_town_by_day() {
    let session = morning(Coast::with_many_houses().unwrap(), (0.0, 0.0), &[]);
    let out: WildlifeWatch = resource(&session);
    let is_out = |wanted: Species| out.animals.iter().any(|(species, ..)| *species == wanted);
    assert!(is_out(Species::Cat), "{out:?}");
    assert!(!is_out(Species::Raccoon) && !is_out(Species::Skunk));
}

#[test]
fn cats_run_off_a_cat_that_strays() {
    let mut session = morning(
        Coast::with_many_houses().unwrap(),
        (0.0, 190.0),
        &[("territory.strays_every_s", 2.0)],
    );
    wait_for(&mut session, "rival", |watch| watch.driven_off >= 1);
    assert!(heard(&session, NoiseKind::Yowl) >= 1);
    // On its own ground each does as it likes.
    let session = morning(
        Coast::with_many_houses().unwrap(),
        (0.0, 190.0),
        &[("territory.enabled", 0.0)],
    );
    assert_eq!(resource::<WildlifeWatch>(&session).driven_off, 0);
}
