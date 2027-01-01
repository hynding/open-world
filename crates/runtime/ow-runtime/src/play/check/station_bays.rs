//! The headless check of a fire station with bays.
//!
//! A fire engine and an ambulance stand inside behind shut doors. Somebody falls ill, a door goes
//! up, the ambulance drives out, and the door comes down behind it. Once done it comes back,
//! backs in, and stands where it stood before. Then the player opens a door by hand, and one
//! that goes away for good is made up for by another that comes along the road.

use super::fixtures::{face, step_to};
use super::medics::{call, town_on, wait_for_help};
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{BayWatch, Refuge, TrafficWatch};
use ow_built::Hall;
use ow_geo::Geodetic;
use ow_math::Transform;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;

/// How far north of the start the station is, in metres: it looks south at the back road.
const STATION_NORTH_M: f64 = 164.0;
/// Where the player is who calls, in metres east and north of the start.
const CALLS_FROM_M: (f64, f64) = (-20.0, 48.0);
/// How far from them somebody falls ill at most, in metres.
const WITHIN_M: f64 = 35.0;
/// How many seconds somebody is waited for who could.
const MOST_TRIES: u32 = 240;
/// The longest an ambulance may take to set out and to be back inside, in seconds.
const SETS_OUT_WITHIN_S: f64 = 60.0;
const HOME_WITHIN_S: f64 = 240.0;
/// How long a door takes to come down and a little more, in seconds.
const SHUTS_IN_S: f64 = 8.0;
/// How often it is looked how things stand, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;
/// How far a vehicle may stand from where it stood before, in metres.
const SAME_PLACE_M: f64 = 0.1;
/// The farthest anything in the traffic may be moved in a tick, in metres.
const LARGEST_STEP_M: f64 = 1.0;

/// What the check of a fire station with bays measured. Times are in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationBaysReport {
    /// How long after somebody fell ill the ambulance had left its bay.
    pub out_s: f64,
    /// How long after its crew was done it stood in its bay again.
    pub home_s: f64,
    /// How many frames the check took.
    pub frames: u32,
}

/// Where the vehicles of a kind are, in metres east, north and up of the start.
fn places(session: &Session, of: StandIn) -> Vec<(f64, f64, f64)> {
    let Some(server) = session.simulation.server() else {
        return Vec::new();
    };
    let world = server.world();
    let seen = world
        .iter::<Appearance>()
        .filter(|(_, look)| matches!(look, Appearance::Figure { kind, .. } if *kind == of));
    seen.filter_map(|(entity, _)| world.get::<Transform>(entity))
        .map(|at| {
            let at = session.frame.to_local(at.translation);
            (at.x, -at.z, at.y)
        })
        .collect()
}

/// How far open each of the doors stands, 0 to 1.
fn doors(session: &Session) -> Vec<f64> {
    let watch: BayWatch = resource(session);
    watch.bays.iter().map(|(.., open)| *open).collect()
}

/// Runs a fire station with bays on `physics` and reports how it went, or says what went wrong.
pub fn check_station_bays(physics: Box<dyn PhysicsPort>) -> Result<StationBaysReport, String> {
    let mut coast = Coast::with_crossroads()?;
    coast.hall_north_m = Some((STATION_NORTH_M, Hall::FireStation));
    let mut session = town_on(physics, coast, |config, coast| {
        config.stations.fire = vec![Refuge {
            name: "Made-up Station 1".to_owned(),
            place: coast.place(0.0, STATION_NORTH_M),
            heading_rad: 0.0,
        }];
        for (rule, value) in [
            ("emergency.within_m", WITHIN_M),
            ("emergency.back_after_s", 5.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.run("the crews in their station", 3.0)?;
    let roads: TrafficWatch = resource(&session);
    expect(roads.standing == 2 && roads.inside == 2, || {
        format!(
            "{} stand at the station, {} of them inside",
            roads.standing, roads.inside
        )
    })?;
    expect(doors(&session) == [0.0, 0.0], || {
        format!("the doors stand open by night: {:?}", doors(&session))
    })?;
    let stood = places(&session, StandIn::Ambulance);

    // Where the roads go round, so that there is a way back.
    step_to(
        &mut session,
        "walking to the loop of the roads",
        CALLS_FROM_M,
        1.0,
        90.0,
    )?;
    // Not at each moment is somebody walking there.
    let mut tries = 0;
    while let Err(why) = call(&mut session) {
        tries += 1;
        expect(tries < MOST_TRIES, || why.clone())?;
    }
    let mut out_s = 0.0;
    let mut most_open = 0.0_f64;
    loop {
        session.run("the ambulance driving out", LOOKS_EVERY_S)?;
        out_s += LOOKS_EVERY_S;
        most_open = doors(&session).into_iter().fold(most_open, f64::max);
        let driving = places(&session, StandIn::AmbulanceHurrying);
        if driving
            .first()
            .is_some_and(|at| at.1 < STATION_NORTH_M - 20.0)
        {
            break;
        }
        expect(out_s < SETS_OUT_WITHIN_S, || {
            format!("no ambulance has driven out: {driving:?}")
        })?;
    }
    expect(most_open > 0.9, || {
        format!("it drove out by a door {most_open:.2} open")
    })?;
    session.run("the door coming down", SHUTS_IN_S)?;
    expect(doors(&session) == [0.0, 0.0], || {
        format!("a door stays open: {:?}", doors(&session))
    })?;
    // Nobody drives out without being called, and no door goes up without being heard.
    let said = |kind: NoiseKind| super::sound::said(&session, kind);
    let (called, moved) = (said(NoiseKind::StationTones), said(NoiseKind::BayDoor));
    expect(called == 1 && moved == 2, || {
        format!("{called} calls were heard in the station and {moved} doors that moved")
    })?;
    let roads: TrafficWatch = resource(&session);
    expect(roads.inside == 1, || format!("{} are inside", roads.inside))?;

    wait_for_help(&mut session)?;
    let mut home_s = 0.0;
    let mut heads_home = false;
    loop {
        session.run("the ambulance coming back", LOOKS_EVERY_S)?;
        home_s += LOOKS_EVERY_S;
        let roads: TrafficWatch = resource(&session);
        heads_home |= roads.homing > 0;
        if roads.backed_in == 1 {
            break;
        }
        expect(home_s < HOME_WITHIN_S, || {
            let at = places(&session, StandIn::Ambulance);
            format!("no ambulance is back in: heads home {heads_home}, at {at:?}")
        })?;
    }
    let roads: TrafficWatch = resource(&session);
    expect(roads.inside == 2, || format!("{} are inside", roads.inside))?;
    expect(roads.largest_step_m < LARGEST_STEP_M, || {
        format!("one jumped {:.2} m", roads.largest_step_m)
    })?;
    let stands = places(&session, StandIn::Ambulance);
    let is_same = stood.iter().zip(&stands).all(|(was, is)| {
        (was.0 - is.0).hypot(was.1 - is.1) < SAME_PLACE_M && (was.2 - is.2).abs() < SAME_PLACE_M
    });
    expect(is_same && stands.len() == 1, || {
        format!("it stood at {stood:?} and stands at {stands:?}")
    })?;
    session.run("the door coming down", SHUTS_IN_S)?;
    expect(doors(&session) == [0.0, 0.0], || {
        format!("a door stays open: {:?}", doors(&session))
    })?;

    open_by_hand(&mut session)?;
    Ok(StationBaysReport {
        out_s,
        home_s,
        frames: session.frames,
    })
}

/// Has the player walk to a bay and open its door.
fn open_by_hand(session: &mut Session) -> Result<(), String> {
    let watch: BayWatch = resource(session);
    let (sill, heading_rad, _): (Geodetic, f64, f64) =
        watch.bays.first().copied().ok_or("there is no bay")?;
    let at = session.frame.to_local(sill.to_ecef());
    let before = (
        at.x + heading_rad.sin() * 1.2,
        -at.z + heading_rad.cos() * 1.2,
    );
    step_to(session, "walking to the bay", before, 0.3, 120.0)?;
    face(session, heading_rad + std::f64::consts::PI)?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to open the bay door", || {
        format!("{prompt:?} is offered before the bay")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("the door going up", SHUTS_IN_S)?;
    let open = doors(session);
    expect(open.first() == Some(&1.0), || {
        format!("the player opened a door, and they stand so: {open:?}")
    })?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to shut the bay door", || {
        format!("{prompt:?} is offered before the open bay")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_ambulance_leaves_its_bay_and_backs_in_again_on_the_null_engine() {
        let report = check_station_bays(Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
        assert!(report.out_s > 5.0 && report.home_s > 10.0, "{report:?}");
    }
}
