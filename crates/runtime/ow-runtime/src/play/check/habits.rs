//! What animals do of their own accord: pelicans plunge for fish, coyotes run after rabbits
//! that get away, and cats are about in town by day and hold their ground against one another.

use super::strike::{heard, resource};
use super::{Coast, Session};
use crate::play::WildlifeWatch;
use ow_null::NullPhysics;
use ow_session::PlayerActivity::OnFoot;
use ow_sky::WorldTime;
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

/// The same with more birds than usual, by the water of a coast, at an hour.
fn by_the_water(hour: f64, rules: &[(&str, f64)]) -> Session {
    let all: Vec<(&str, f64)> = [("time.fixed_hour", hour)]
        .into_iter()
        .chain(rules.iter().copied())
        .collect();
    morning(Coast::new().unwrap(), (0.0, -45.0), &all)
}

#[test]
fn gulls_sit_out_the_rain_on_the_sand_and_get_up_when_somebody_comes() {
    let mut session = by_the_water(12.0, &[("weather.fixed", 6.0)]);
    wait_for(&mut session, "gull on the sand", |watch| {
        watch.standing >= 5
    });
    // How far off each gull is, toward where, and how high over the player's feet.
    let gulls = |session: &Session, (east_m, north_m): (f64, f64)| -> Vec<(f64, f64, f64)> {
        let watch: WildlifeWatch = resource(session);
        let feet_m = session.coast.place(east_m, north_m).height_m;
        let all = watch.animals.iter();
        all.filter(|(species, ..)| *species == Species::Gull)
            .map(|(_, place, ..)| {
                let at = session.frame.to_local(place.to_ecef());
                let (east, north) = (at.x - east_m, -at.z - north_m);
                let over_m = place.height_m - feet_m;
                (east.hypot(north), east.atan2(north), over_m)
            })
            .collect()
    };
    // They run at the nearest that stands.
    let mut came_near = false;
    for _ in 0..900 {
        let here = session.run("running at them", 0.1).unwrap();
        let all = gulls(&session, (here.east_m, here.north_m));
        let stands = all
            .iter()
            .filter(|(away_m, _, over_m)| *over_m < 0.3 * away_m + 1.0);
        let nearest = stands.min_by(|a, b| a.0.total_cmp(&b.0)).copied();
        came_near |= nearest.is_some_and(|(away_m, ..)| away_m < 14.0);
        if came_near
            && all
                .iter()
                .any(|(away_m, _, over_m)| *away_m < 40.0 && *over_m > 4.0)
        {
            return;
        }
        session.set(|input| {
            input.heading_rad = nearest.map_or(0.0, |(_, toward, _)| toward) as f32;
            input.forward = 1.0;
            input.sprint = true;
        });
    }
    panic!("they do not mind, {came_near}");
}

#[test]
fn birds_come_to_a_shoal_of_fish() {
    let mut session = by_the_water(12.0, &[("weather.fixed", 0.0)]);
    wait_for(&mut session, "shoal with birds", |watch| watch.feeding >= 5);
    let before = resource::<WildlifeWatch>(&session).plunges;
    session.run("the feast", 30.0).unwrap();
    assert!(resource::<WildlifeWatch>(&session).plunges >= before + 3);
}

#[test]
fn animals_go_off_when_their_time_is_over_and_do_not_vanish() {
    let coast = Coast::new().unwrap();
    let start = coast.place(0.0, -45.0);
    let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
        config.start = start;
        // A little before the sun sets.
        config.start_time = WorldTime::from_utc(2024, 6, 11, 2, 40, 0.0);
        for (rule, value) in [
            ("time.speed", 20.0),
            ("wildlife.density", 50.0),
            ("wildlife.most_animals", 150.0),
            ("weather.fixed", 0.0),
            ("traffic.density", 0.0),
        ] {
            config.rules.set(rule, value).unwrap();
        }
    })
    .unwrap();
    wait_for(&mut session, "gull on its way home", |watch| {
        watch.leaving > 0
    });
}
