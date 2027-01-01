//! What is heard in drains and tents, at docks and squares, under fireworks and where houses are
//! built.

use super::*;
use crate::garland_mesh::color_of;
use ow_agents::Festival;
use ow_built::HouseStage;

const PERSON: Vec3 = Vec3::new(0.5, 1.8, 0.3);

fn over(metres: f64) -> DVec3 {
    here() + here().normalize_or(DVec3::Y) * metres
}

fn windy(listener: &mut Listener, wind_m_s: f64) {
    listener.status.weather.wind_east_m_s = wind_m_s;
    listener.status.weather.wind_north_m_s = 0.0;
}

#[test]
fn a_cover_is_heard_as_it_is_laid_aside_and_back_and_not_by_who_comes_later() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let lid = Vec3::new(0.7, 0.1, 0.7);
    listener.put(5, StandIn::OpenManhole, lid, aside(6.0));
    listener.run(3.0);
    assert_eq!(listener.times(Recipe::ManholeLid), 0, "it lay there before");
    listener.snapshot.entities.clear();
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::ManholeLid), 1);
    listener.put(6, StandIn::OpenManhole, lid, aside(6.0));
    listener.put(7, StandIn::OpenManhole, lid, aside(90.0));
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::ManholeLid), 2);
}

#[test]
fn whoever_climbs_a_shaft_is_heard_on_each_rung() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let chamber = Vec3::new(2.0, 3.0, 2.0);
    let climb = |listener: &mut Listener| {
        for frame in 0..90 {
            let down_m = f64::from(frame) * FRAME_S * 0.9;
            let at = aside(4.0) + (over(-down_m) - here());
            listener.put(8, StandIn::OnLadder, PERSON, at);
            listener.frame();
        }
    };
    climb(&mut listener);
    assert_eq!(listener.times(Recipe::Rung), 0, "a ladder of rope");
    listener.put(9, StandIn::DrainChamber, chamber, aside(4.0));
    climb(&mut listener);
    let rungs = listener.times(Recipe::Rung);
    assert!((7..=9).contains(&rungs), "{rungs} in 2.7 m");
}

#[test]
fn a_drain_has_steps_drips_and_water_that_roars_in_a_storm() {
    let mut listener = Listener::new(PlayerActivity::InDrain);
    listener.around.cave = Some(ow_terrain::CaveNear {
        is_shut: false,
        ..cave(Some(12.0), true)
    });
    listener.status.speed_m_s = 1.4;
    listener.run(20.0);
    let steps = listener.times(Recipe::StepStone);
    assert!((33..=40).contains(&steps), "{steps} in 28 m");
    assert!(listener.times(Recipe::Drip) > 0);
    assert!(listener.goes_on(Recipe::Brook) && !listener.goes_on(Recipe::Culvert));
    listener.status.speed_m_s = 0.0;
    listener.status.weather.rain_mm_h = 6.0;
    listener.status.weather.wetness = 0.9;
    listener.run(2.0);
    assert_eq!(listener.times(Recipe::StepStone), steps);
    assert!(listener.goes_on(Recipe::Culvert));
    listener.status.speed_m_s = 1.4;
    listener.run(2.0);
    assert!(listener.times(Recipe::StepWet) > 1);
}

#[test]
fn a_tent_is_pitched_slept_in_and_packed_up() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    windy(&mut listener, 0.5);
    listener.run(2.0);
    let size = Vec3::new(1.5, 1.2, 2.2);
    listener.put(5, StandIn::Tent, size, aside(1.8));
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::TentUp), 1);
    assert!(!listener.goes_on(Recipe::Flutter) && !listener.goes_on(Recipe::RainOnTent));
    windy(&mut listener, 9.0);
    listener.status.weather.rain_mm_h = 4.0;
    listener.run(1.0);
    assert!(listener.goes_on(Recipe::Flutter));
    let outside = gain_of(&mut listener, Recipe::RainOnTent);
    assert_eq!(listener.times(Recipe::Zip), 0);
    listener.status.activity = PlayerActivity::Sleeping;
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::Zip), 1);
    assert!(gain_of(&mut listener, Recipe::RainOnTent) > outside);
    listener.status.activity = PlayerActivity::OnFoot;
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::Zip), 2);
    listener.snapshot.entities.clear();
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::TentUp), 2);
    assert!(!listener.goes_on(Recipe::RainOnTent));
}

#[test]
fn hands_are_heard_along_bars_and_not_of_who_swings_on_rings() {
    for (speed_m_s, grips) in [(0.7, 5..=8), (4.0, 0..=0)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        for frame in 0..105 {
            let along_m = f64::from(frame) * FRAME_S * speed_m_s;
            listener.put(8, StandIn::OnRings, PERSON, aside(3.0 + along_m));
            listener.frame();
        }
        let times = listener.times(Recipe::Grip);
        assert!(grips.contains(&times), "{times} at {speed_m_s} m/s");
    }
}

#[test]
fn fireworks_are_let_off_crackle_and_are_marvelled_at() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.has_fireworks = true;
    listener.run(40.0);
    assert!(listener.times(Recipe::Mortar) > 15);
    assert!(listener.times(Recipe::ShellWhistle) > 1);
    assert!(listener.times(Recipe::Crackle) > 4);
    assert_eq!(listener.times(Recipe::Ooh), 0, "nobody is there");
    for id in 0..6 {
        listener.put(
            20 + id,
            StandIn::Person,
            PERSON,
            aside(5.0 + 1.5 * id as f64),
        );
    }
    listener.run(40.0);
    assert!(listener.times(Recipe::Ooh) > 1);
    assert_eq!(listener.times(Recipe::Cheer), 0);
    listener.status.has_fireworks = false;
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::Cheer), 1);
}

#[test]
fn a_fountain_needs_power_a_cart_its_hours_and_a_flag_the_wind() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    windy(&mut listener, 0.5);
    listener.around.things = vec![
        (Prop::GroundJets, aside(6.0)),
        (Prop::TacoStand, aside(-5.0)),
        (Prop::WarningFlags, aside(8.0)),
    ];
    let on = |listener: &Listener| {
        [Recipe::Jets, Recipe::Sizzle, Recipe::Flutter].map(|recipe| listener.goes_on(recipe))
    };
    listener.run(0.5);
    assert_eq!(on(&listener), [true, true, false]);
    windy(&mut listener, 9.0);
    listener.hour = 23.0;
    listener.status.power_on = false;
    listener.run(0.5);
    assert_eq!(on(&listener), [false, false, true]);
}

#[test]
fn docks_creak_lines_knock_in_the_wind_and_a_bell_rings_now_and_then() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    windy(&mut listener, 0.5);
    listener.around.harbor = Harbor {
        floats: vec![aside(4.0), aside(60.0)],
        masts: vec![aside(12.0)],
        things: vec![(Prop::HarborBell, aside(9.0))],
    };
    listener.run(20.0);
    assert!(listener.goes_on(Recipe::Dock) && !listener.goes_on(Recipe::Halyards));
    assert_eq!(listener.times(Recipe::ShipBell), 0);
    windy(&mut listener, 7.0);
    listener.run(60.0);
    assert!(listener.goes_on(Recipe::Halyards));
    let rings = listener.times(Recipe::ShipBell);
    assert!((2..=9).contains(&rings), "{rings} in a minute");
    // The tide goes up, and it is the same dock.
    listener.around.harbor.floats = vec![aside(4.0) + (over(0.5) - here())];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Dock));
}

#[test]
fn the_food_of_a_festival_sizzles_and_an_ordinary_stall_does_not() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.put(5, StandIn::Stall, Vec3::new(3.0, 3.1, 2.6), aside(4.0));
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Sizzle) && !listener.goes_on(Recipe::Steam));
    for (festival, recipe) in [
        (Festival::Seaside, Recipe::Sizzle),
        (Festival::Harvest, Recipe::Steam),
    ] {
        listener.alter(5, |stall| {
            if let Appearance::Figure { color, .. } = &mut stall.appearance {
                *color = color_of(festival);
            }
        });
        listener.run(0.5);
        assert!(listener.goes_on(recipe), "{festival:?}");
    }
}

#[test]
fn a_house_is_worked_on_while_its_crew_is_there() {
    for (stage, recipe) in [
        (HouseStage::ComingDown, Recipe::TearingDown),
        (HouseStage::Cleared, Recipe::CementMixer),
        (HouseStage::Framed, Recipe::Framing),
        (HouseStage::Finishing, Recipe::FittingOut),
    ] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.around.works = vec![HouseWork {
            stage,
            posts: vec![aside(20.0), aside(24.0)],
        }];
        listener.run(75.0);
        assert!(!listener.goes_on(recipe), "nobody is at work on {stage:?}");
        listener.put(8, StandIn::Person, PERSON, aside(24.5));
        let worked = (0..8)
            .filter(|_| {
                listener.run(25.0);
                listener.goes_on(recipe)
            })
            .count();
        assert!((4..=8).contains(&worked), "{worked} of 8 at {stage:?}");
    }
}

#[test]
fn a_car_that_brakes_as_hard_as_it_can_screeches() {
    for (slows_m_s2, screeches) in [(5.0, true), (3.0, false)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        let (mut along_m, mut speed_m_s, mut heard) = (-45.0, 18.0_f64, false);
        for frame in 0..150 {
            if frame > 45 {
                speed_m_s = (speed_m_s - slows_m_s2 * FRAME_S).max(0.0);
            }
            along_m += speed_m_s * FRAME_S;
            listener.put(5, StandIn::Car, CAR, aside(along_m));
            listener.frame();
            heard |= listener.goes_on(Recipe::Skid);
        }
        assert_eq!(heard, screeches, "{slows_m_s2} m/s2");
    }
}
