//! The headless check of what a world is like, and of changing it while it is played.
//!
//! A player jumps on Earth, chooses the Moon in their settings and jumps again: six times as
//! high, seen the same by the client that leads its own steps. They put everything back and
//! jump as before. What was recorded plays back the same, changes and all. Then the sea
//! comes over the place where a car and some loose things stand: they float, the car's
//! engine is dead, it fills up and goes down, and when the sea has gone all of it lies on
//! the ground. An adapter without collisions has nothing that floats.

use super::replay::replay;
use super::strike::resource;
use super::{Coast, RATE_HZ, Session, expect};
use crate::play::{AdriftWatch, Flood, HaulWatch, Recording, SurgeWatch};
use crate::settings::OwnWorld;
use ow_nature::Globe;
use ow_null::NullScript;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How far the sea is asked to come up, in metres: over the head of whoever stands at the
/// start.
const ASKED_M: f64 = 14.0;
/// How long the sea takes to come up, stays up and takes to fall back, in seconds.
const RISE_S: f64 = 12.0;
const HOLD_S: f64 = 40.0;
const FALL_S: f64 = 12.0;
/// How long the car floats in this check, in seconds.
const FLOATS_S: f64 = 15.0;
/// How far a crate's or a ball's middle may be from the top of the water it floats in, in
/// metres.
const NEAR_TOP_M: f64 = 0.4;

/// What the check of the laws of a world measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NatureReport {
    /// How high a jump went on Earth and on the Moon, in metres.
    pub jumps_m: (f64, f64),
    /// How long the one on the Moon took, in seconds.
    pub aloft_s: f64,
    /// How many digests of a replay with the changes in it matched the recording's.
    pub digests: u64,
    /// What floated, on an adapter with collisions.
    pub afloat: Option<AfloatReport>,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// What floated when the sea came up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AfloatReport {
    /// How many loose things were in the water.
    pub things: usize,
    /// How far the one furthest from it was from the top of the water, in metres.
    pub off_top_m: f64,
    /// How long after the car was in the water it had gone down, in seconds.
    pub sank_after_s: f64,
}

/// Chooses what the player's world is like in their settings.
fn choose(session: &mut Session, change: impl FnOnce(&mut OwnWorld)) -> Result<(), String> {
    let client = session.simulation.client_mut().ok_or("no client half")?;
    let mut settings = client.settings().clone();
    change(&mut settings.world);
    client.set_settings(settings);
    session.run("the world changing", 0.3)?;
    Ok(())
}

/// Jumps and gives how high it went, in metres, and how long it took, in seconds.
fn jump(session: &mut Session) -> Result<(f64, f64), String> {
    let from_m = session.run("standing", 0.5)?.height_m;
    session.set(|input| input.jump = true);
    session.run("jumping", 0.1)?;
    session.set(|input| input.jump = false);
    let mut highest_m: f64 = 0.0;
    for frame in 0..(20.0 * RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        highest_m = highest_m.max(at.height_m - from_m);
        if frame > 10 && at.height_m - from_m < 0.02 {
            return Ok((highest_m, 0.1 + f64::from(frame) / RATE_HZ));
        }
    }
    Err("the player never came down again".to_owned())
}

/// Walks and jumps in worlds whose laws are at the ends of what they may be: whoever is
/// there and what lies about stay in the world.
fn check_extremes(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    for (gravity, air, grip, bounce, strength, wind) in [
        (3, 0, 5, 95, 10, 1_000),
        (400, 1_000, 100, 0, 1_000, 0),
        (3, 1_000, 5, 95, 1_000, 1_000),
        (400, 0, 5, 95, 10, 1_000),
    ] {
        choose(&mut session, |world| {
            (world.gravity_percent, world.air_percent) = (gravity, air);
            (world.grip_percent, world.bounce_percent) = (grip, bounce);
            (world.strength_percent, world.wind_percent) = (strength, wind);
        })?;
        session.set(|input| (input.forward, input.jump) = (1.0, true));
        session.run("a world at its extremes", 3.0)?;
        session.set(|input| (input.forward, input.jump) = (0.0, false));
        let at = session.run("a world at its extremes", 1.0)?;
        let loose = resource::<HaulWatch>(&session).loose;
        let heights = loose.iter().map(|at| at.height_m).chain([at.height_m]);
        for height_m in heights {
            expect((-20.0..500.0).contains(&height_m), || {
                format!("something is at {height_m} m with gravity at {gravity}%, air at {air}%")
            })?;
        }
    }
    Ok(session.frames)
}

/// Has the sea come over a car and some loose things and gives how they floated.
fn check_afloat(physics: Box<dyn PhysicsPort>) -> Result<(AfloatReport, u32), String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        for (name, value) in [
            ("surge.most_m", ASKED_M),
            ("surge.rise_seconds", RISE_S),
            ("surge.hold_seconds", HOLD_S),
            ("surge.fall_seconds", FALL_S),
            ("afloat.car_floats_s", FLOATS_S),
        ] {
            let _ = config.rules.set(name, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let dry: AdriftWatch = resource(&session);
    expect(dry == AdriftWatch::default(), || {
        format!("something floats on dry land: {dry:?}")
    })?;
    let lay = resource::<HaulWatch>(&session).loose.len();
    expect(lay > 0, || "nothing loose was put out".to_owned())?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Flood { metres: ASKED_M });

    let mut wet_s: Option<f64> = None;
    let mut sank_after_s: Option<f64> = None;
    let (mut things, mut off_top_m) = (0, 0.0);
    let mut stopped = false;
    let step_s = 0.25;
    for step in 0..((RISE_S + HOLD_S) / step_s) as u32 {
        let now_s = f64::from(step) * step_s;
        session.run("the sea standing over it", step_s)?;
        let seen: AdriftWatch = resource(&session);
        let Some((_, full, under)) = seen.cars.first().copied() else {
            continue;
        };
        let since_s = now_s - *wet_s.get_or_insert(now_s);
        stopped |= full > 0.1;
        // A light ball leaves the water for a moment now and then.
        things = things.max(seen.things);
        // It is up at first, though the water is over where it stood.
        if (2.0..FLOATS_S * 0.4).contains(&since_s) {
            expect(under < 0.8, || {
                format!("the car is {under:.2} under after {since_s:.1} s: {seen:?}")
            })?;
        }
        if under > 0.98 && sank_after_s.is_none() {
            sank_after_s = Some(since_s);
            let rose_m = resource::<SurgeWatch>(&session).rise_m;
            let top_m = f64::from(session.status().sea_level_m) + rose_m;
            let loose = resource::<HaulWatch>(&session).loose;
            off_top_m = loose
                .iter()
                .map(|at| (at.height_m - top_m).abs())
                .fold(0.0, f64::max);
        }
    }
    let sank_after_s = sank_after_s.ok_or("the car never went down")?;
    expect(stopped, || "the car never took in water".to_owned())?;
    expect(things == lay && off_top_m < NEAR_TOP_M, || {
        format!("{things} of {lay} things float, up to {off_top_m:.2} m from the top")
    })?;
    session.run("the sea going back", FALL_S + 4.0)?;
    let after: AdriftWatch = resource(&session);
    // A ball may have gone out with the sea.
    expect(after.things < things && after.cars.is_empty(), || {
        format!("something floats where the sea has gone: {after:?}")
    })?;
    let report = AfloatReport {
        things,
        off_top_m,
        sank_after_s,
    };
    Ok((report, session.frames))
}

/// Changes the laws of a world on the adapters `physics` makes and reports how it went, or
/// says what went wrong.
pub fn check_nature(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<NatureReport, String> {
    let mut session = Session::start(physics(), Coast::new()?, |config| config.record = true)?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let (on_earth_m, _) = jump(&mut session)?;
    choose(&mut session, |world| {
        let (gravity, air) = (17, 0);
        (world.gravity_percent, world.air_percent) = (gravity, air);
    })?;
    let client = session.simulation.client().ok_or("no client half")?;
    let told = client.session().nature;
    let asked = client.settings().world.globe();
    expect(
        asked == Some(Globe::Moon) && told.gravity_m_s2 == Globe::Moon.pull_and_air().0,
        || format!("the client asked for {asked:?} and was told of {told:?}"),
    )?;
    let (on_the_moon_m, aloft_s) = jump(&mut session)?;
    let times = on_the_moon_m / on_earth_m;
    expect((5.0..7.0).contains(&times) && aloft_s > 2.5, || {
        format!("{on_earth_m:.2} m on Earth, {on_the_moon_m:.2} m on the Moon in {aloft_s:.1} s")
    })?;
    choose(&mut session, |world| *world = OwnWorld::default())?;
    let (again_m, _) = jump(&mut session)?;
    expect((again_m - on_earth_m).abs() < 0.03, || {
        format!("{on_earth_m:.2} m at first and {again_m:.2} m with everything put back")
    })?;
    let recording: Recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned()
        .ok_or("nothing was recorded")?;
    expect(recording.changes.len() == 2, || {
        format!("the changes were not recorded: {:?}", recording.changes)
    })?;
    let recording = Recording::decode(&recording.encode()).map_err(|error| error.to_string())?;
    let played = replay(
        &recording,
        &session.coast,
        physics(),
        Box::new(NullScript::default()),
    )?;
    expect(played.matched(), || {
        format!("the replay came out otherwise: {played:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    frames += check_extremes(physics())?;
    let another = physics();
    let afloat = if another.capabilities().collisions {
        let (report, more) = check_afloat(another)?;
        frames += more;
        Some(report)
    } else {
        None
    };
    Ok(NatureReport {
        jumps_m: (on_earth_m, on_the_moon_m),
        aloft_s,
        digests: played.compared,
        afloat,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_world_is_made_the_moon_and_the_earth_again() {
        let report = check_nature(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.jumps_m.1 > 2.0, "{report:?}");
    }
}
