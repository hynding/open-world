use super::*;
use ow_sound::NoiseKind;

fn model(listener: &mut Listener, id: u64, prop: Prop, at: DVec3) {
    listener.put(id, StandIn::Bird, Vec3::ONE, at);
    listener.alter(id, |entity| {
        entity.appearance = Appearance::Primitive {
            shape: PrimitiveShape::Prop(prop),
            size: prop.size_m(),
            color: [1.0; 4],
        };
        entity.transform.rotation = upright().as_quat();
    });
}

/// How something stands that stands straight up here.
fn upright() -> DQuat {
    LocalFrame::at_ecef(here()).orientation()
}

#[test]
fn a_bar_is_heard_while_it_is_open_and_somebody_is_in_it() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let person = Vec3::new(0.5, 1.75, 0.3);
    for id in 20..26 {
        listener.put(id, StandIn::Sitting, person, aside(6.0 + id as f64 * 0.2));
    }
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::BarGlasses));
    model(&mut listener, 30, Prop::Jukebox, aside(11.0));
    listener.run(1.0);
    assert!(listener.goes_on(Recipe::BarGlasses) && !listener.goes_on(Recipe::DanceFeet));
    listener.put(31, StandIn::Dancing, person, aside(9.0));
    listener.run(90.0);
    assert!(listener.goes_on(Recipe::DanceFeet));
    let laughs = listener.times(Recipe::Laughs);
    assert!((1..=11).contains(&laughs), "{laughs}");
    listener.snapshot.entities.clear();
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::BarGlasses) && !listener.goes_on(Recipe::DanceFeet));
}

#[test]
fn a_truck_cools_its_goods_while_boxes_stand_by_it() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let truck = ow_vehicles::CarKind::BoxTruck.size_m(CAR);
    listener.put(40, StandIn::Car, truck, aside(12.0));
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::TruckCooler));
    model(&mut listener, 41, Prop::Carton, aside(8.0));
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::TruckCooler));
}

#[test]
fn a_quarter_winds_down_as_its_power_goes_and_up_when_it_is_back() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::WindsUp), 0);
    listener.status.power_on = false;
    listener.run(1.0);
    let heard = |it: &Listener| [Recipe::WindsDown, Recipe::WindsUp].map(|one| it.times(one));
    assert_eq!(heard(&listener), [1, 0]);
    listener.status.power_on = true;
    listener.run(1.0);
    assert_eq!(heard(&listener), [1, 1]);
}

#[test]
fn a_pump_house_runs_on_power_and_a_generator_without() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.things = vec![
        (Prop::PumpHouse, aside(8.0)),
        (Prop::StandbyGenerator, aside(-8.0)),
    ];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::WaterPumps) && !listener.goes_on(Recipe::Generator));
    listener.status.power_on = false;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::WaterPumps) && listener.goes_on(Recipe::Generator));
}

#[test]
fn a_generator_of_a_mission_runs_once_it_stands_up_again() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    model(&mut listener, 50, Prop::StandbyGenerator, aside(8.0));
    listener.alter(50, |entity| {
        let leans = upright() * DQuat::from_axis_angle(DVec3::Z, 0.2);
        entity.transform.rotation = leans.as_quat();
    });
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Generator));
    model(&mut listener, 50, Prop::StandbyGenerator, aside(8.0));
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Generator));
}

#[test]
fn a_balloon_strains_once_it_is_full() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for (share, strains) in [(0.3, false), (1.0, true)] {
        listener.put(60, StandIn::LiftBalloon, Vec3::splat(1.5), aside(4.0));
        listener.alter(60, |entity| entity.transform.scale = Vec3::splat(share));
        listener.run(0.5);
        assert_eq!(listener.goes_on(Recipe::SkinStrains), strains, "{share}");
    }
}

#[test]
fn water_that_runs_out_of_a_pipe_is_said_each_second_and_goes_on() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for _ in 0..4 {
        listener.noises = vec![Noise {
            kind: NoiseKind::Leaks,
            at: aside(5.0),
            energy_j: 0.0,
        }];
        listener.run(1.0);
    }
    assert_eq!(listener.times(Recipe::MainLeaks), 4);
}
