use super::*;
use ow_math::{DVec3, Vec3};

const DT: f64 = 1.0 / 60.0;

fn worked(machine: &mut Machine, controls: MachineControls, seconds: f64) {
    for _ in 0..(seconds / DT) as u32 {
        machine.step(&controls, &MachineRules::default(), 0.0, DT);
    }
}

fn raise(by: f64) -> MachineControls {
    MachineControls {
        raise: by,
        ..MachineControls::default()
    }
}

#[test]
fn forks_go_up_and_down_and_stop_at_both_ends() {
    for kind in [MachineKind::Forklift, MachineKind::PalletTruck] {
        let mut machine = Machine::at_rest(kind, 0.0, 0.0);
        let low = holds_at(kind, &machine.joints).unwrap();
        worked(&mut machine, raise(1.0), 10.0);
        let high = holds_at(kind, &machine.joints).unwrap();
        assert!(high.y > low.y + 0.1 && high.z == low.z, "{kind:?} {high:?}");
        worked(&mut machine, raise(-1.0), 12.0);
        assert_eq!(holds_at(kind, &machine.joints), Some(low));
    }
}

#[test]
fn the_ones_on_wheels_roll_and_the_cranes_stay() {
    let ahead = MachineControls {
        forward: 1.0,
        right: 0.5,
        ..MachineControls::default()
    };
    for kind in MachineKind::ALL {
        let mut machine = Machine::at_rest(kind, 1.0, 20.0);
        worked(&mut machine, ahead, 4.0);
        assert_eq!(machine.speed_m_s > 1.0, kind.rolls(), "{kind:?}");
        assert_eq!(machine.heading_rad != 1.0, kind.rolls(), "{kind:?}");
        assert!(machine.is_finite());
    }
}

#[test]
fn a_digger_reaches_where_it_is_told_to() {
    let mut digger = Machine::at_rest(MachineKind::Digger, 1.0, 0.0);
    let look = MachineControls {
        arm_to_rad: Some(2.5),
        arm_out: Some(1.0),
        raise: -1.0,
        ..MachineControls::default()
    };
    worked(&mut digger, look, 6.0);
    assert!((digger.joints[0] - 1.5).abs() < 0.02, "{digger:?}");
    let teeth = hangs_from(MachineKind::Digger, &digger.joints).unwrap();
    assert!(teeth.y < 0.05, "it reaches the ground: {teeth:?}");
    // The teeth are where the parts that are drawn say they are.
    let bucket = links(MachineKind::Digger, &digger.joints)[4].unwrap();
    let off = bucket.at_m.as_dvec3() - teeth;
    assert!(off.x.hypot(off.z) < 1e-4 && off.y > 0.4, "{off:?}");
}

#[test]
fn the_arm_of_a_digger_hangs_together() {
    for reach in [1.0, 1.6, 2.1, 2.6] {
        for height in [-0.2, 0.5, 1.2, 2.4] {
            let parts = links(MachineKind::Digger, &[0.7, reach, height, 0.5]);
            let [_, _, boom, stick, bucket] = parts.map(Option::unwrap);
            // The same places in the model: the elbow from the foot, and the end from there.
            let elbow = boom.at_m + boom.turn * Vec3::new(0.0, 1.25, -0.85);
            let end = stick.at_m + stick.turn * Vec3::new(0.0, -0.95, -0.8);
            assert!(elbow.distance(stick.at_m) < 1e-3, "{reach} {height}");
            assert!(end.distance(bucket.at_m) < 1e-3, "{reach} {height}");
            assert!(stick.at_m.y > 0.4, "its elbow is up");
        }
    }
}

#[test]
fn a_crane_sets_its_hook_down_wherever_it_likes() {
    for (kind, jib_m) in [
        (MachineKind::QuayCrane, 0.0),
        (MachineKind::TowerCrane, 24.0),
    ] {
        let mut crane = Machine::at_rest(kind, 0.0, jib_m);
        let before = hangs_from(kind, &crane.joints).unwrap();
        let out = MachineControls {
            forward: 1.0,
            right: 1.0,
            raise: -1.0,
            ..MachineControls::default()
        };
        worked(&mut crane, out, 30.0);
        let after = hangs_from(kind, &crane.joints).unwrap();
        assert!(after.x.hypot(after.z) > before.x.hypot(before.z) + 1.0);
        assert!(after.y - crane.joints[2] < 0.0, "the hook is on the ground");
        // The arm that is drawn ends where the line hangs from.
        let parts = links(kind, &crane.joints);
        let line = parts.into_iter().flatten().find(|link| link.long > 2.0);
        assert!(line.unwrap().at_m.as_dvec3().distance(after) < 1e-3);
    }
}

#[test]
fn the_end_of_a_quay_cranes_arm_is_where_it_is_drawn() {
    for reach in [1.5, 2.6, 3.4, 5.0] {
        let joints = [0.6, reach, 2.0, 0.0];
        let tip = hangs_from(MachineKind::QuayCrane, &joints).unwrap();
        assert!((tip.x.hypot(tip.z) - reach).abs() < 1e-6);
        let end = links(MachineKind::QuayCrane, &joints)[2].unwrap();
        let drawn = end.at_m + end.turn * Vec3::new(0.0, 1.55, -2.66);
        assert!(drawn.as_dvec3().distance(tip) < 2e-3, "{drawn:?} {tip:?}");
    }
}

#[test]
fn joints_are_told_finely_enough_to_be_drawn() {
    let mut crane = Machine::at_rest(MachineKind::TowerCrane, 0.0, 31.3);
    crane.joints[0] = -3.1;
    let told = crane.told(false).joints();
    for (one, other) in told.iter().zip(crane.joints) {
        assert!((one - other).abs() < 0.002, "{one} {other}");
    }
    let loaded = crane.told(true).joints();
    assert!(loaded[2] < 0.0, "its line is not drawn straight down");
    assert_eq!(loaded[3], told[3]);
    let drawn = links(MachineKind::TowerCrane, &loaded);
    assert_eq!(drawn.iter().flatten().count(), 2);
}

#[test]
fn nonsense_moves_nothing() {
    let mut digger = Machine::at_rest(MachineKind::Digger, 0.0, 0.0);
    let was = digger;
    let bad = MachineControls {
        forward: f64::NAN,
        right: f64::INFINITY,
        raise: f64::NAN,
        arm_to_rad: Some(f64::NAN),
        arm_out: Some(f64::NAN),
        curls: None,
    };
    digger.step(&bad, &MachineRules::default(), f64::NAN, DT);
    digger.step(&raise(1.0), &MachineRules::default(), 0.0, f64::NAN);
    assert_eq!(digger, was);
    assert_ne!(
        hangs_from(MachineKind::Digger, &digger.joints),
        Some(DVec3::ZERO)
    );
}

#[test]
fn a_heavy_load_makes_it_slower() {
    let rules = MachineRules::default();
    let ahead = MachineControls {
        forward: 1.0,
        ..MachineControls::default()
    };
    let gone = |held: f64| {
        let mut lift = Machine::at_rest(MachineKind::Forklift, 0.0, 0.0);
        for _ in 0..300 {
            lift.step(&ahead, &rules, held, DT);
        }
        lift.speed_m_s
    };
    assert!(gone(1.0) < gone(0.0) * 0.8);
}
