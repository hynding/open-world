//! What is heard of jets and bikes, where people watch something, of barriers, and of what stands
//! in yards and on roofs.

use super::*;
use crate::play::sound::own::{RACES_DB, races};
use ow_math::Quat;
use ow_session::{FlownRigging, Rigged};

const PERSON: Vec3 = Vec3::new(0.5, 1.8, 0.3);
const JET: Vec3 = Vec3::new(12.0, 4.0, 14.0);

fn rigged(wheels_out: f32, flaps_out: f32) -> Option<FlownRigging> {
    Some(FlownRigging {
        wheels_out,
        flaps_out,
        runs: 0.6,
        ..FlownRigging::default()
    })
}

#[test]
fn flaps_whirr_while_they_move_and_wheels_lock_at_the_end() {
    let mut listener = Listener::new(PlayerActivity::Flying);
    listener.put(1, StandIn::Jet, JET, here());
    listener.status.rigging = rigged(1.0, 0.0);
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::FlapMotor));
    for frame in 1..=30 {
        listener.status.rigging = rigged(1.0, 0.02 * frame as f32);
        listener.frame();
        assert!(listener.goes_on(Recipe::FlapMotor));
    }
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::FlapMotor));
    assert_eq!(listener.times(Recipe::WheelsLock), 0);
    for out in [0.7, 0.4, 0.1] {
        listener.status.rigging = rigged(out, 0.6);
        listener.run(0.1);
        assert!(listener.goes_on(Recipe::Hydraulics));
    }
    listener.status.rigging = rigged(0.0, 0.6);
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::WheelsLock), 1);
    assert!(!listener.goes_on(Recipe::Hydraulics));
}

#[test]
fn the_wheels_of_another_jet_are_heard_as_they_fold() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.put(9, StandIn::Jet, JET, aside(60.0));
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::WheelsLock), 0);
    listener.alter(9, |jet| {
        if let Appearance::Figure { dents, .. } = &mut jet.appearance {
            *dents = dents.with_rigged(Rigged {
                wheels_up: true,
                ..dents.rigged()
            });
        }
    });
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::WheelsLock), 1);
}

#[test]
fn the_engine_of_a_bike_races_on_one_wheel_and_in_the_air() {
    assert_eq!(races(0.0, 0.1), 0.0, "up a steep street");
    assert_eq!(races(0.0, 0.75), 1.0);
    assert_eq!(races(0.0, -0.5), 0.0, "on its front wheel");
    assert_eq!(races(0.6, 0.0), 1.0);
    let mut listener = Listener::new(PlayerActivity::Riding);
    listener.status.speed_m_s = 12.0;
    listener.put(1, StandIn::Bike, Vec3::new(0.8, 1.1, 2.1), here());
    let on_both_db = gain_of(&mut listener, Recipe::Motorcycle);
    listener.status.above_m = 0.8;
    listener.run(1.0);
    let in_air_db = gain_of(&mut listener, Recipe::Motorcycle);
    assert!((in_air_db - on_both_db - RACES_DB).abs() < 0.3);
}

#[test]
fn an_arm_hums_as_it_goes_up_and_knocks_when_it_is_there() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.put(
        5,
        StandIn::CrossingArm,
        Vec3::new(4.0, 0.1, 0.1),
        aside(8.0),
    );
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::ArmMotor));
    for frame in 0..40 {
        let up_rad = frame as f32 / 40.0 * 1.4;
        listener.alter(5, |arm| {
            arm.transform.rotation = Quat::from_axis_angle(Vec3::Z, up_rad);
        });
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::ArmMotor));
    assert_eq!(listener.times(Recipe::Clank), 0);
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::ArmMotor));
    assert_eq!(listener.times(Recipe::Clank), 1);
}

#[test]
fn watchers_of_a_race_ring_bells_and_dancers_elsewhere_do_not() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for id in 0..3 {
        let at = aside(12.0 + id as f64);
        listener.put(10 + id, StandIn::Dancing, PERSON, at);
    }
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Cowbells));
    listener.put(5, StandIn::RaceArch, Vec3::new(5.0, 4.0, 1.0), aside(5.0));
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Cowbells));
}

#[test]
fn cameras_click_and_people_cheer_while_guests_go_by() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for id in 0..5 {
        let at = aside(8.0 + id as f64);
        listener.put(10 + id, StandIn::Filming, PERSON, at);
        listener.put(20 + id, StandIn::Dancing, PERSON, at + DVec3::splat(1.0));
    }
    listener.run(30.0);
    assert!(!listener.goes_on(Recipe::Cameras));
    assert_eq!(listener.times(Recipe::Cheer), 0);
    listener.put(5, StandIn::Gowned, PERSON, aside(6.0));
    listener.run(60.0);
    assert!(listener.goes_on(Recipe::Cameras));
    let cheers = listener.times(Recipe::Cheer);
    assert!((2..=8).contains(&cheers), "{cheers} in a minute");
}

#[test]
fn what_stands_in_yards_runs_when_it_would() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.weather.wind_east_m_s = 0.5;
    listener.status.weather.wind_north_m_s = 0.0;
    listener.around.things = vec![
        (Prop::CoolingUnit, aside(4.0)),
        (Prop::StandbyGenerator, aside(-4.0)),
        (Prop::RaisedHenHouse, aside(6.0)),
        (Prop::WeatherVane, aside(-6.0)),
    ];
    let on = |listener: &mut Listener| {
        listener.run(0.5);
        [
            Recipe::Blower,
            Recipe::EngineLow,
            Recipe::Clucks,
            Recipe::VaneSqueak,
        ]
        .map(|recipe| listener.goes_on(recipe))
    };
    assert_eq!(on(&mut listener), [false, false, true, false]);
    listener.status.weather.temperature_c = 29.0;
    assert_eq!(on(&mut listener), [true, false, true, false]);
    listener.status.power_on = false;
    listener.sun_rad = -0.5;
    listener.status.weather.wind_east_m_s = 8.0;
    assert_eq!(on(&mut listener), [false, true, false, true]);
}

#[test]
fn a_grill_sizzles_only_while_somebody_cooks_on_it() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Sizzle));
    listener.around.grills = vec![aside(7.0)];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Sizzle));
}

#[test]
fn a_saw_goes_on_without_a_gap_and_a_falling_tree_is_heard_twice() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let noise = |kind| Noise {
        kind,
        at: aside(9.0),
        energy_j: 0.0,
    };
    for _ in 0..4 {
        listener.noises.push(noise(NoiseKind::Saws));
        listener.run(1.0);
    }
    assert_eq!(listener.times(Recipe::ChainSaw), 4);
    listener.noises.push(noise(NoiseKind::TreeCreaks));
    listener.run(2.0);
    listener.noises.push(noise(NoiseKind::TreeLands));
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::TreeCreaks), 1);
    assert_eq!(listener.times(Recipe::CrownLands), 1);
}
