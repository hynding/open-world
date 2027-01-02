//! Bridges, sewers, lawns, garages, the sea, burning cars, tape and hulls.

use super::*;
use ow_sound::NoiseKind;

const ONE: Vec3 = Vec3::ONE;

fn wind(listener: &mut Listener, m_s: f64) {
    listener.status.weather.wind_east_m_s = m_s;
    listener.status.weather.wind_north_m_s = 0.0;
}

#[test]
fn a_car_smoulders_catches_burns_and_is_put_out() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let fire = |listener: &mut Listener, high_m: f32| {
        let size = Vec3::new(1.3, high_m, 1.3);
        listener.put(70, StandIn::CarFire, size, aside(8.0));
        listener.run(1.0);
    };
    fire(&mut listener, 0.6);
    assert!(listener.goes_on(Recipe::Smoulders) && !listener.goes_on(Recipe::CarBurns));
    assert_eq!(listener.times(Recipe::FlamesCatch), 0);
    fire(&mut listener, 1.4);
    fire(&mut listener, 2.6);
    assert!(listener.goes_on(Recipe::CarBurns) && !listener.goes_on(Recipe::Smoulders));
    assert_eq!(listener.times(Recipe::FlamesCatch), 1);
    assert_eq!(listener.times(Recipe::Quenched), 0);
    fire(&mut listener, 0.6);
    assert_eq!(listener.times(Recipe::Quenched), 1);
    assert!(!listener.goes_on(Recipe::CarBurns));
}

#[test]
fn a_fire_that_dies_down_by_itself_does_not_hiss() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for step in 0..20 {
        let size = Vec3::new(1.3, 2.5 - 0.1 * step as f32, 1.3);
        listener.put(70, StandIn::CarFire, size, aside(8.0));
        listener.run(0.2);
    }
    assert_eq!(listener.times(Recipe::Quenched), 0);
}

#[test]
fn fuel_is_heard_while_its_pool_spreads() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let pool = |across_m: f32| Vec3::new(across_m, 0.02, across_m);
    listener.put(71, StandIn::FuelPool, pool(3.0), aside(5.0));
    listener.run(3.0);
    // It lay there before.
    assert!(!listener.goes_on(Recipe::FuelRuns));
    listener.put(71, StandIn::FuelPool, pool(3.4), aside(5.0));
    listener.run(3.0);
    assert!(listener.goes_on(Recipe::FuelRuns));
    listener.run(12.0);
    assert!(!listener.goes_on(Recipe::FuelRuns));
}

#[test]
fn tape_is_pulled_out_flutters_and_tears() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    wind(&mut listener, 6.0);
    listener.run(2.0);
    for id in 0..4 {
        listener.put(80 + id, StandIn::Tape, ONE, aside(6.0 + 3.0 * id as f64));
        listener.run(0.5);
    }
    assert_eq!(listener.times(Recipe::TapePulled), 4);
    assert!(listener.goes_on(Recipe::TapeFlutters));
    assert_eq!(listener.times(Recipe::TapeTears), 0);
    listener.snapshot.entities.retain(|it| it.id.0 != 81);
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::TapeTears), 1);
    wind(&mut listener, 0.5);
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::TapeFlutters));
    // A crew that leaves takes all of it down.
    listener.snapshot.entities.clear();
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::TapeTears), 1);
}

#[test]
fn people_who_exercise_breathe_and_jump() {
    let person = Vec3::new(0.5, 1.75, 0.3);
    for (kind, recipe) in [
        (StandIn::YogaTree, Recipe::Breaths),
        (StandIn::PushingUp, Recipe::Breaths),
        (StandIn::StarJumping, Recipe::JumpFeet),
    ] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        for id in 20..25 {
            listener.put(id, kind, person, aside(4.0 + id as f64 * 0.1));
        }
        listener.run(1.0);
        assert!(listener.goes_on(recipe), "{kind:?}");
        listener.snapshot.entities.clear();
        listener.run(1.0);
        assert!(!listener.goes_on(recipe), "{kind:?}");
    }
}

#[test]
fn a_sewer_has_its_own_water_and_runs_when_it_is_dry() {
    for (activity, recipe) in [
        (PlayerActivity::InSewer, Recipe::SewerFlow),
        (PlayerActivity::InDrain, Recipe::Brook),
    ] {
        let mut listener = Listener::new(activity);
        listener.run(0.5);
        assert!(listener.goes_on(recipe), "{activity:?}");
    }
}

#[test]
fn water_wells_up_through_a_cover_and_hisses_from_a_hydrant() {
    for (high_m, recipe) in [(0.35, Recipe::WellsUp), (6.0, Recipe::HullWash)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        let size = Vec3::new(0.5, high_m, 0.5);
        listener.put(72, StandIn::BrokenHydrant, size, aside(5.0));
        listener.run(0.5);
        assert!(listener.goes_on(recipe), "{high_m}");
    }
}

/// Drives in a circle for two seconds, so fast in metres per second and in radians per second.
fn turns(listener: &mut Listener, speed_m_s: f32, turns_rad_s: f64) {
    listener.status.speed_m_s = speed_m_s;
    let level = LocalFrame::at_ecef(here()).orientation();
    for step in 0..(2.0 / FRAME_S) as u32 {
        let turned = DQuat::from_rotation_y(turns_rad_s * FRAME_S * f64::from(step));
        listener.alter(1, |own| own.transform.rotation = (level * turned).as_quat());
        listener.frame();
    }
}

#[test]
fn tyres_squeal_in_the_turns_of_a_garage_only() {
    for (in_garage, turns_rad_s, squeals) in
        [(true, 0.5, true), (false, 0.5, false), (true, 0.02, false)]
    {
        let mut listener = Listener::new(PlayerActivity::Driving);
        listener.around.in_garage = in_garage;
        listener.put(1, StandIn::Car, CAR, here());
        turns(&mut listener, 5.0, turns_rad_s);
        let heard = listener.goes_on(Recipe::TyreSqueal);
        assert_eq!(heard, squeals, "{in_garage} {turns_rad_s}");
        assert_eq!(listener.times(Recipe::DeckJoint) > 0, in_garage);
    }
}

#[test]
fn a_hull_slaps_the_water_as_it_comes_down_on_a_wave() {
    for (high_m, slaps) in [(0.5, true), (0.02, false)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        let boat = Vec3::new(2.2, 1.5, 6.0);
        let up = here().normalize_or(DVec3::Y);
        for step in 0..(6.0 / FRAME_S) as u32 {
            let seconds = FRAME_S * f64::from(step);
            let wave_m = high_m * (seconds * 4.0).sin();
            let at = aside(20.0 + 8.0 * seconds) + up * wave_m;
            listener.put(73, StandIn::Boat, boat, at);
            listener.frame();
        }
        let times = listener.times(Recipe::HullSlap);
        assert_eq!((2..=5).contains(&times), slaps, "{high_m}: {times}");
        assert!(slaps || times == 0, "{times}");
    }
}

#[test]
fn a_car_wash_is_said_each_second_and_who_counts_has_a_voice() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for _ in 0..3 {
        listener.noises = vec![Noise {
            kind: NoiseKind::Washes,
            at: aside(3.0),
            energy_j: 0.0,
        }];
        listener.run(1.0);
    }
    assert_eq!(listener.times(Recipe::Washes), 3);
    assert!(NoiseKind::Coaches.is_spoken() && NoiseKind::Guides.is_spoken());
    assert!(!NoiseKind::SingingBowl.is_spoken());
}

#[test]
fn a_boat_goes_down_once_and_a_caller_keeps_their_own_voice() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    // Somebody else stands right there, whose voice it is not.
    let person = Vec3::new(0.5, 1.75, 0.3);
    listener.put(20, StandIn::Person, person, aside(1.0));
    for kind in [NoiseKind::HullSinks, NoiseKind::PhoneTalk] {
        assert!(!kind.is_spoken(), "{kind:?}");
    }
    for kind in [NoiseKind::HeyThere, NoiseKind::WantsBall] {
        assert!(kind.is_spoken(), "{kind:?}");
    }
    let mut says = |kind: NoiseKind, away_m: f64, energy_j: f32, for_s: f64| {
        let at = aside(away_m);
        listener.noises = vec![Noise { kind, at, energy_j }];
        listener.run(for_s);
    };
    for _ in 0..4 {
        says(NoiseKind::HullSinks, 9.0, 0.0, 1.0);
    }
    says(NoiseKind::PhoneTalk, 0.5, 0.8, 0.5);
    // Each second of it goes on from the one before.
    assert_eq!(listener.times(Recipe::HullSinks), 4);
    assert_eq!(listener.times(Recipe::PhoneTalk), 1);
}

fn says(listener: &mut Listener, kind: NoiseKind, for_s: f64) {
    listener.noises = vec![Noise {
        kind,
        at: aside(3.0),
        energy_j: 0.0,
    }];
    listener.run(for_s);
}

#[test]
fn a_ladder_is_heard_to_run_out_and_boots_on_its_rungs() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for _ in 0..3 {
        says(&mut listener, NoiseKind::LadderSlides, 1.0);
    }
    assert_eq!(listener.times(Recipe::LadderSlides), 3);
    let up = here().normalize_or(DVec3::Y);
    let (person, section) = (Vec3::new(0.5, 1.75, 0.3), Vec3::new(0.86, 0.3, 6.6));
    // The same climb is silent where there is no ladder to be seen.
    for (is_there, heard) in [(false, false), (true, true)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        if is_there {
            listener.put(81, StandIn::RaisedLadder, section, aside(8.0));
        }
        for step in 0..(4.0 / FRAME_S) as u32 {
            let high_m = 0.7 * FRAME_S * f64::from(step);
            listener.put(82, StandIn::OnLadder, person, aside(8.0) + up * high_m);
            listener.frame();
        }
        assert_eq!(listener.times(Recipe::LadderRung) >= 3, heard);
        assert_eq!(listener.times(Recipe::Rung), 0);
    }
}

#[test]
fn many_who_run_are_a_crowd_of_feet_and_are_clapped_for() {
    let person = Vec3::new(0.5, 1.75, 0.3);
    for (many, speed_m_s, heard) in [(8, 3.5, true), (2, 3.5, false), (8, 0.8, false)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.put(90, StandIn::Dancing, person, aside(12.0));
        for step in 0..(2.0 / FRAME_S) as u32 {
            let gone_m = speed_m_s * FRAME_S * f64::from(step);
            for who in 0..many {
                let at = aside(8.0 + f64::from(who) + gone_m);
                listener.put(100 + u64::from(who as u32), StandIn::Person, person, at);
            }
            listener.frame();
        }
        assert_eq!(listener.goes_on(Recipe::ManyFeet), heard, "{many}");
        assert_eq!(listener.goes_on(Recipe::Clapping), heard, "{many}");
    }
}

#[test]
fn a_load_knocks_and_hums_with_the_speed_of_its_car() {
    let van = Vec3::new(2.03, 2.49, 5.7);
    let look = |id: u64| {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.put(id, StandIn::Car, van, aside(10.0));
        let entity = &listener.snapshot.entities[0];
        crate::car_loads::load_of(NetId(id), &entity.appearance).map(|load| load.prop)
    };
    let with = (200..900).find(|id| look(*id) == Some(ow_props::Prop::LaddersOnARack));
    let without = (200..900).find(|id| look(*id).is_none());
    for (id, speed_m_s, knocks, hums) in [
        (with.unwrap(), 18.0, true, true),
        (with.unwrap(), 5.0, true, false),
        (without.unwrap(), 18.0, false, false),
    ] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        for step in 0..(1.5 / FRAME_S) as u32 {
            let at = aside(-15.0 + speed_m_s * FRAME_S * f64::from(step));
            listener.put(id, StandIn::Car, van, at);
            listener.frame();
        }
        let heard = [Recipe::LoadRattles, Recipe::StrapsHum].map(|it| listener.goes_on(it));
        assert_eq!(heard, [knocks, hums], "{speed_m_s}");
    }
}

#[test]
fn what_sounds_in_a_bus_goes_with_those_in_it() {
    let loud = |activity: PlayerActivity, away_m: f64| {
        let mut listener = Listener::new(activity);
        listener.noises = vec![Noise {
            kind: NoiseKind::NextStop,
            at: aside(away_m),
            energy_j: 0.0,
        }];
        listener.run(0.5);
        let mut played = listener.sound.mixer.played.iter();
        let (_, loud) = played.find(|(it, _)| *it == Recipe::NextStop).unwrap();
        *loud
    };
    // Wherever the bus was as it began, it is as near.
    let aboard = [1.5, 5.0].map(|away_m| loud(PlayerActivity::OnBus, away_m));
    let beside = [1.5, 5.0].map(|away_m| loud(PlayerActivity::OnFoot, away_m));
    assert!((aboard[0] / aboard[1] - 1.0).abs() < 0.01, "{aboard:?}");
    assert!(beside[0] > beside[1] * 1.5, "{beside:?}");
}

#[test]
fn a_timed_try_ends_with_a_medal_or_without() {
    use ow_scenario::Medal;
    use ow_session::{AttemptStatus, Finish};
    let attempt = |clock_s: f32, finish: Option<Finish>| AttemptStatus {
        id: "round-the-pier".to_owned(),
        course: 1,
        chosen: true,
        clock_s,
        finish,
    };
    let ended = |medal: Option<Medal>| {
        let seconds = 31.0;
        attempt(31.0, Some(Finish { seconds, medal }))
    };
    for (then, won, over) in [
        (ended(Some(Medal::ALL[0])), 1, 0),
        (ended(None), 0, 1),
        (attempt(0.0, None), 0, 1),
        (attempt(31.0, None), 0, 0),
    ] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.status.attempt = Some(attempt(30.0, None));
        listener.run(0.2);
        listener.status.attempt = Some(then);
        listener.run(0.5);
        let heard = [Recipe::MedalWon, Recipe::TryIsOver].map(|it| listener.times(it));
        assert_eq!(heard, [won, over]);
    }
}
