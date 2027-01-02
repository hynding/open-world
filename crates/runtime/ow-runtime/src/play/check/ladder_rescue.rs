//! The headless check of fire crews with a ladder.
//!
//! Somebody is locked out on the roof of a building beside a main road. A fire engine comes,
//! raises its ladder, and one of its crew climbs up and brings them down. The same is done for
//! somebody at a window high up, and for a player on the roof who calls on the phone. With the
//! rules off nobody gets stuck.

use super::medics::count;
use super::sound::heard_in;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Session, TOWER_HALF_M, expect};
use crate::play::{CordonWatch, FarRescueWatch, GetStuck};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;

/// How far north of the start the middle of the building is, in metres: its front looks at the
/// main road.
const NORTH_M: f64 = 84.0;
/// How high it is, in metres.
const HIGH_M: f32 = 11.0;
/// The longest all of it may take, in seconds.
const WITHIN_S: f64 = 200.0;
/// How often it is looked how things stand, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;
/// How far up somebody has to be to be on the roof or at a window, in metres over the start.
const UP_M: f64 = 2.5;

/// What the check of fire crews with a ladder measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LadderRescueReport {
    /// How long it took to have somebody down from the roof and from a window, in seconds.
    pub roof_s: f64,
    /// See [`LadderRescueReport::roof_s`].
    pub window_s: f64,
    /// The same for a player who stood on the roof. Nothing on an engine where nothing of a
    /// building is solid.
    pub player_s: Option<f64>,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts beside the main road, or so many metres north of it and over the ground.
fn begins(physics: Box<dyn PhysicsPort>, at: Option<(f64, f64)>) -> Result<Session, String> {
    let mut coast = Coast::with_crossroads()?;
    coast.tower_north_m = Some(NORTH_M);
    coast.tower_is_flats = true;
    coast.tower_high_m = HIGH_M;
    let start = at.map(|(north_m, aloft_m)| (coast.place(0.0, north_m), aloft_m));
    let mut session = Session::start(physics, coast, |config| {
        if let Some((place, aloft_m)) = start {
            config.start = place;
            config.aloft_m = Some(aloft_m);
        }
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("time.fixed_hour", 12.0),
            ("traffic.density", 0.5),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
            ("far_rescue.sets_out_after_s", 2.0),
            ("far_rescue.roof_calls_an_hour", 0.0),
            ("far_rescue.window_calls_an_hour", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing somewhere", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the roads filling", 4.0)?;
    Ok(session)
}

/// Waits until a fire crew has brought somebody down. Returns how long that took, in seconds.
fn wait(session: &mut Session) -> Result<f64, String> {
    let (mut waited_s, mut raised, mut climbed, mut told) = (0.0, 0, 0, String::new());
    loop {
        session.run("the fire crew at work", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        raised = raised.max(count(session, StandIn::RaisedLadder));
        climbed = climbed.max(count(session, StandIn::OnLadder));
        let prompt = session.status().prompt;
        if !told.contains(&prompt) {
            told.push_str(&prompt);
            told.push('\n');
        }
        let watch: FarRescueWatch = resource(session);
        if watch.by_crew + watch.players_fetched > 0 {
            expect(watch.last_kind == 5 && raised >= 2 && climbed >= 2, || {
                format!(
                    "{raised} sections were raised, {climbed} were on the rungs: {watch:?}, \
                     told {told:?}"
                )
            })?;
            expect(
                told.contains("A fire engine with a ladder is on its way"),
                || format!("nobody was told of the engine but {told:?}"),
            )?;
            break;
        }
        expect(waited_s < WITHIN_S, || {
            format!("nobody was brought down in {waited_s} s: {watch:?}, told {told:?}")
        })?;
    }
    // The ladder is taken in and the tape comes down.
    session.run("the crew taking its ladder in", 30.0)?;
    let left = count(session, StandIn::RaisedLadder);
    let closed = resource::<CordonWatch>(session).closed;
    expect(left == 0 && closed == 0, || {
        format!("{left} sections of the ladder are left, {closed} places closed off")
    })?;
    heard_in(
        session,
        &[
            NoiseKind::LadderTurns,
            NoiseKind::LadderSlides,
            NoiseKind::LadderLocks,
            NoiseKind::EasyNow,
        ],
    )?;
    Ok(waited_s)
}

/// Has somebody fetched from high up.
fn fetched(
    physics: Box<dyn PhysicsPort>,
    how: GetStuck,
    words: &str,
    frames: &mut u32,
) -> Result<f64, String> {
    let mut session = begins(physics, None)?;
    session.run("nobody being stuck", 5.0)?;
    for _ in 0..20 {
        let server = session.simulation.server_mut().ok_or("no server half")?;
        server.world_mut().insert_resource(how);
        session.run("somebody getting stuck", 0.2)?;
        if resource::<FarRescueWatch>(&session).stuck > 0 {
            break;
        }
    }
    let watch: FarRescueWatch = resource(&session);
    let someone = watch.someone.ok_or(format!("nobody can be {how:?}"))?;
    let prompt = session.status().prompt;
    expect(prompt.contains(words), || {
        format!("of somebody {how:?} the player is told {prompt:?}")
    })?;
    let up_m = session.frame.to_local(someone.to_ecef()).y;
    expect(up_m > UP_M, || format!("they are {up_m:.1} m up"))?;
    let took_s = wait(&mut session)?;
    heard_in(&session, &[NoiseKind::Relieved])?;
    *frames += session.frames;
    Ok(took_s)
}

/// Has a player on the roof call for a crew.
fn fetches_player(physics: Box<dyn PhysicsPort>, frames: &mut u32) -> Result<Option<f64>, String> {
    let north_m = NORTH_M - TOWER_HALF_M * 0.5;
    let mut session = begins(physics, Some((north_m, f64::from(HIGH_M) + 1.0)))?;
    let on_roof = session.run("standing on the roof", 1.0)?;
    if on_roof.clearance_m < f64::from(HIGH_M) * 0.7 {
        return Ok(None);
    }
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let line = choice_for(&session.status(), "Call for a rescue crew")?;
    choose(&mut session, line)?;
    let took_s = wait(&mut session)?;
    let after = session.run("being down", 1.0)?;
    *frames += session.frames;
    expect(
        after.activity == PlayerActivity::OnFoot && on_roof.height_m - after.height_m > UP_M,
        || format!("the player was on the roof at {on_roof:?} and is at {after:?}"),
    )?;
    Ok(Some(took_s))
}

/// Has people fetched from a roof and a window by ladder on `physics` and reports how that
/// went, or says what went wrong.
pub fn check_ladder_rescue(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<LadderRescueReport, String> {
    let mut frames = 0;
    let roof_s = fetched(
        physics(),
        GetStuck::OnARoof,
        "locked out on a roof",
        &mut frames,
    )?;
    let window_s = fetched(
        physics(),
        GetStuck::AtAWindow,
        "cannot get out of their room",
        &mut frames,
    )?;
    let player_s = fetches_player(physics(), &mut frames)?;
    Ok(LadderRescueReport {
        roof_s,
        window_s,
        player_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_fire_crew_fetches_people_by_ladder_on_the_null_engine() {
        let report = check_ladder_rescue(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.roof_s > 0.0 && report.window_s > 0.0, "{report:?}");
    }
}
