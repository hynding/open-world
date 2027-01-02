//! The headless check of what a mission can ask for beside talks and ways.
//!
//! An automatic player goes through one mission three times: it takes a picture, mends a
//! pump, directs the traffic where roads meet, keeps the pump whole from somebody who is after
//! it, and follows him unseen. Once all goes well, once the pump is broken, and once he sees
//! who follows her.

use super::attempt_mission::{MissionAttempt, attempt_mission};
use super::{Coast, expect};
use crate::ServerPorts;
use crate::play::PlayConfig;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;

/// The places of the mission, in metres east and north of the start: whoever offers it, what
/// there is a picture of, the pump, where roads meet, where somebody comes from who is after the
/// pump, where somebody goes who is followed, and where he comes from.
const PLACES_M: [(f64, f64); 7] = [
    (-6.0, 8.0),
    (-30.0, 40.0),
    (-10.0, 30.0),
    (40.0, 60.0),
    (-45.0, 30.0),
    (-150.0, 110.0),
    (-60.0, 60.0),
];
/// The longest an attempt may take, in seconds.
const MOST_S: f64 = 420.0;

/// The mission: `{A}`, `{B}` and so on stand for its places.
const PUMP: &str = "scenario pump\ntitle The pump\n\
    cast ada {A} 180 | Ada Fennimore\n\
    cast vin {E} 90 later | Vin Marsh\n\
    cast moe {G} 270 later | Moe Tranter\n\
    sight tree {B} 1.5 3 | the old tree\n\
    object pump pool-pump {C} 90 broken needs wrench | the pump\n\
    step talk ada | Talk to Ada.\n\
    say The power is gone, and so is the water.\nanswer I will help.\ndo give wrench 1\n\
    stage square\nstep tasks | See to the square.\ndo come vin\ndo raid vin pump\n\
    task photo tree | Take a picture of the old tree.\n\
    task repair pump | Mend the pump.\n\
    task direct {D} 4 | Direct the traffic.\n\
    stage guard\nstep defend pump 70 | Keep the pump whole.\ndo come moe\ndo send moe {F}\n\
    way broken ruined pump\n\
    stage after\nstep arrive moe {F} 6 | Follow Moe unseen.\nthen well\n\
    way noticed seen moe 1\n\
    end broken | The pump is gone for good.\n\
    end noticed | Moe runs for it.\n";

/// Has the automatic player go for an ending of a mission whose places are so many metres east
/// and north of the start.
pub(super) fn attempted(
    (mission, places_m): (&str, &[(f64, f64)]),
    coast: &Coast,
    ending: &str,
    physics: Box<dyn PhysicsPort>,
) -> Result<MissionAttempt, String> {
    let mut text = mission.to_owned();
    for (name, (east_m, north_m)) in ('A'..).zip(places_m) {
        let at: Geodetic = coast.place(*east_m, *north_m);
        let degrees = format!("{} {}", at.latitude_deg(), at.longitude_deg());
        text = text.replace(&format!("{{{name}}}"), &degrees);
    }
    let mut ports = ServerPorts::null();
    ports.physics = physics;
    ports.geodata = Box::new(coast.geodata());
    let mut config = PlayConfig::free_play(coast.start, 0.0);
    config.scenario = Scenario::parse(&text).map_err(|error| error.to_string())?;
    config.set_local_hour(12.0);
    for (rule, value) in [
        ("time.fixed_hour", 12.0),
        ("traffic.density", 3.0),
        ("ecology.plants", 0.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
    Ok(attempt_mission(ports, config, ending, MOST_S)?.0)
}

/// The endings of the mission: with all well, with the pump broken, and with the player seen.
pub const MISSION_DEEDS: [&str; 3] = ["well", "broken", "noticed"];

/// Goes through the mission to one of its endings, one of [`MISSION_DEEDS`], on the adapter
/// `physics` makes. Returns how long it took, in seconds, or says what went wrong.
pub fn check_mission_deeds(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    ending: &str,
) -> Result<f64, String> {
    let coast = Coast::with_crossroads()?;
    let well = format!("{PUMP}end well | The square is itself again.\n");
    let seen = attempted((&well, &PLACES_M), &coast, ending, physics())?;
    let ended = seen.ended.as_ref();
    let (at_s, ended) = ended.ok_or_else(|| format!("no ending {ending}: {seen:?}"))?;
    expect(ended == ending && seen.failures.is_empty(), || {
        format!("sought {ending}: {seen:?}")
    })?;
    Ok(*at_s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn took_s(ending: &str) -> f64 {
        check_mission_deeds(|| Box::new(NullPhysics::new()), ending).unwrap()
    }

    // One test for each, for them to go on side by side.
    #[test]
    fn a_square_is_seen_to() {
        assert!(took_s(MISSION_DEEDS[0]) > 60.0);
    }

    #[test]
    fn a_pump_that_nobody_guards_is_broken() {
        assert!(took_s(MISSION_DEEDS[1]) > 60.0);
    }

    #[test]
    fn who_comes_too_near_is_seen() {
        // The traffic she directs is soon through.
        let took_s = took_s(MISSION_DEEDS[2]);
        assert!(took_s > 50.0, "{took_s} s");
    }
}
