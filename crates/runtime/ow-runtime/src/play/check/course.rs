//! The headless check that a recording plays back where it does not come
//! out the same bit for bit.
//!
//! A session is recorded on one physics adapter and played back on
//! another, as near as a check can come to a replay on another build or
//! another kind of computer. The player drives, walks and rides, then in
//! a second session falls from the sky and lands under a parachute. The
//! replay must keep to the course all the way.

use super::traversal::walk_to;
use super::{Coast, RATE_HZ, Session, expect};
use crate::play::{PlayServer, Recording, ReplayOutcome};
use crate::{Server, ServerPorts};
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;
use ow_session::PlayerActivity;

/// The scenario the first session is played in: its steps must come out as
/// done in the replay as they did in the recording.
const RUN: &str = "\
scenario course
title There and back
limit 200
medal bronze 150
step enter | Get into the car.
step drive 60 | Drive.
step exit | Get out.
step travel 4 | Walk.
";

/// The furthest a player may stray from the course between two marks, half
/// a second apart, in metres. It is about how far a car at speed goes in a
/// few hundredths of a second.
const STRAYS_AT_MOST_M: f64 = 1.5;

/// What playing recordings back on another physics adapter found.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseReport {
    /// The replay of the drive, the walk and the ride.
    pub on_the_ground: ReplayOutcome,
    /// The replay of the fall and the landing.
    pub in_the_air: ReplayOutcome,
    /// The size of the first recording, in bytes, and its length in
    /// seconds.
    pub size: (usize, f64),
}

/// The recording a session has made, passed through bytes as a file would
/// be.
fn recording_of(session: &Session) -> Result<Recording, String> {
    let recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .ok_or("the session kept no recording")?;
    let read = Recording::decode(&recording.encode())
        .map_err(|error| format!("the recording does not read back: {error}"))?;
    expect(read == *recording, || {
        "the recording read back differs from the one written".to_owned()
    })?;
    Ok(read)
}

/// Plays a recording back on a fresh server on the same bare coast.
fn play_back(
    recording: &Recording,
    physics: Box<dyn PhysicsPort>,
) -> Result<ReplayOutcome, String> {
    let mut ports = ServerPorts::null();
    ports.physics = physics;
    ports.geodata = Box::new(Coast::new()?.geodata());
    let mut server = Server::new(ports, recording.tick_rate_hz);
    server.add_module(Box::new(PlayServer::replaying(
        recording,
        "",
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )?));
    for _ in 0..recording.ticks.len() {
        server.tick();
    }
    server
        .world()
        .resource::<ReplayOutcome>()
        .cloned()
        .ok_or_else(|| "the replay left no outcome".to_owned())
}

/// Records a drive, a walk and a ride.
fn drive_walk_and_ride(physics: Box<dyn PhysicsPort>) -> Result<Recording, String> {
    use PlayerActivity::{Driving, OnFoot, Riding};
    let scenario = Scenario::parse(RUN).map_err(|error| error.to_string())?;
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.scenario = scenario;
        config.record = true;
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "walking to the car", (3.0, 5.0), 1.0, 20.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the car", 3.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 1.0);
    session.run("driving north", 3.0)?;
    session.set(|input| input.right = -0.6);
    // Not for longer: the house is that way.
    session.run("turning", 2.5)?;
    session.set(|input| input.right = 0.3);
    session.run("turning back", 2.0)?;
    session.set(|input| {
        input.right = 0.0;
        input.forward = 0.0;
        input.jump = true;
    });
    session.until("braking", 20.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    let out = session.until("getting out", 5.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "walking away from the car",
        (out.east_m - 12.0, out.north_m - 5.0),
        2.0,
        20.0,
    )?;
    let done = session.status();
    expect(done.scenario_text.starts_with("Bronze"), || {
        format!("the scenario is not finished: {done:?}")
    })?;
    // Back to the start, where the motorcycle is.
    walk_to(&mut session, "walking back", (-5.5, 2.0), 2.0, 90.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == Riding)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    session.run("riding", 4.0)?;
    session.set(|input| input.right = 0.5);
    session.run("riding round", 4.0)?;
    recording_of(&session)
}

/// Records a fall that ends under a parachute.
fn fall_and_land(physics: Box<dyn PhysicsPort>) -> Result<Recording, String> {
    use PlayerActivity::{Freefall, OnFoot, Parachute, Wingsuit};
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.record = true;
        config.aloft_m = Some(500.0);
    })?;
    session.until("falling", 20.0, |m| m.activity == Freefall)?;
    session.run("falling freely", 2.0)?;
    session.set(|input| {
        input.gear_presses += 1;
        input.heading_rad = 0.3;
    });
    session.until("opening the wingsuit", 2.0, |m| m.activity == Wingsuit)?;
    session.set(|input| input.right = 0.4);
    session.run("gliding", 2.0)?;
    session.set(|input| {
        input.right = 0.0;
        input.gear_presses += 1;
    });
    session.until("opening the parachute", 2.0, |m| m.activity == Parachute)?;
    session.set(|input| input.right = 0.5);
    session.run("circling down", 15.0)?;
    session.set(|input| input.right = 0.0);
    session.until("landing", 200.0, |m| m.activity == OnFoot)?;
    session.run("standing", 1.0)?;
    recording_of(&session)
}

/// Records two sessions on `recorded_on` and plays them back on
/// `played_on`, with `altered` done to each recording in between. The
/// replays must differ, or nothing is shown, and yet keep to the course.
pub fn check_course(
    recorded_on: impl Fn() -> Box<dyn PhysicsPort>,
    played_on: impl Fn() -> Box<dyn PhysicsPort>,
    altered: impl Fn(&mut Recording),
) -> Result<CourseReport, String> {
    let kept = |what: &str, mut recording: Recording| {
        altered(&mut recording);
        let outcome = play_back(&recording, played_on())?;
        expect(!outcome.matched(), || {
            format!("the replay of the {what} came out the same bit for bit, which shows nothing")
        })?;
        expect(outcome.kept_course(), || {
            format!("the replay of the {what} left the course: {outcome:?}")
        })?;
        expect(outcome.strayed_m < STRAYS_AT_MOST_M, || {
            format!("the replay of the {what} strayed too far: {outcome:?}")
        })?;
        Ok::<_, String>(outcome)
    };
    let ground = drive_walk_and_ride(recorded_on())?;
    let size = (ground.encode().len(), ground.ticks.len() as f64 / RATE_HZ);
    Ok(CourseReport {
        on_the_ground: kept("drive", ground)?,
        in_the_air: kept("fall", fall_and_land(recorded_on())?)?,
        size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_replay_whose_sums_come_out_otherwise_keeps_to_the_course() {
        // A little more grip, speed and lift stand in for another build.
        let report = check_course(
            || Box::new(NullPhysics::new()),
            || Box::new(NullPhysics::new()),
            |recording| {
                recording.rules.push_str(
                    "character.sprint_speed_m_s 7.1\ncharacter.run_speed_m_s 3.65\n\
                     car.engine_torque_n_m 210\nmotorcycle.mass_kg 262\n\
                     parachute.lift 0.55\nfreefall.mass_kg 86\n",
                );
            },
        )
        .unwrap();
        assert!(report.on_the_ground.put_back > 0, "{report:?}");
        assert!(report.in_the_air.put_back > 0, "{report:?}");
    }

    #[test]
    fn a_recording_without_marks_is_not_held_to_anything() {
        let mut recording = fall_and_land(Box::new(NullPhysics::new())).unwrap();
        let same = play_back(&recording, Box::new(NullPhysics::new())).unwrap();
        assert!(same.matched() && same.kept_course(), "{same:?}");
        assert_eq!((same.put_back, same.strayed_m), (0, 0.0));
        recording.marks.clear();
        recording.rules.push_str("freefall.mass_kg 86\n");
        let left = play_back(&recording, Box::new(NullPhysics::new())).unwrap();
        assert!(!left.matched() && !left.kept_course(), "{left:?}");
    }
}
