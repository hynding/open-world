//! The headless check of a storm surge.
//!
//! A player stands on the made-up beach 2 m above the sea. A surge of
//! 4 m is asked for: they are told, the sea comes up over them and they
//! are afloat where they stood on sand, and carried inland with it. A second surge asked for
//! meanwhile is not begun. The sea falls back and they stand on the
//! sand again, unhurt. With surges switched off, asking does nothing.
//! In a town, the people out on the street run when the sea begins to
//! rise.

use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{Flood, PlayConfig, Refuge, SurgeWatch, TsunamiWave};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// Where the player waits: metres east and north of the start, where
/// the made-up beach is 2 m above the sea.
const WAIT_AT_M: (f64, f64) = (0.0, -60.0);
/// How far the sea is asked to rise, in metres.
const ASKED_M: f64 = 4.0;
/// The least the swimmer's feet leave the sand at the surge's height,
/// in metres: they float low, in 2 m of water.
const LIFTED_M: f64 = 0.3;
/// The least the current of the rising sea carries them inland, in metres.
const CARRIED_M: f64 = 1.0;
/// How long the sea takes to rise in this check, in seconds.
const RISE_S: f64 = 8.0;
/// How long it stands, in seconds.
const HOLD_S: f64 = 6.0;
/// How long it takes to fall back, in seconds.
const FALL_S: f64 = 8.0;

/// What the check of a storm surge measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurgeReport {
    /// How far the sea stood over its level at its height, in metres.
    pub rise_m: f64,
    /// How long after the surge began the player was afloat, in seconds.
    pub afloat_after_s: f64,
    /// How long the player was afloat, in seconds.
    pub afloat_for_s: f64,
    /// How far the rising sea carried the swimmer inland, in metres.
    pub carried_in_m: f64,
    /// How far the player was from where they waited when the sea had
    /// gone back, in metres.
    pub moved_m: f64,
    /// How many townspeople ran when a surge began in a town.
    pub people_ran: u32,
    /// How far a tsunami drew the sea back under its level, in metres.
    pub drew_back_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn watch(session: &Session) -> SurgeWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SurgeWatch>())
        .copied()
        .unwrap_or_default()
}

fn ask(session: &mut Session, metres: f64) -> Result<(), String> {
    session
        .simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Flood { metres });
    Ok(())
}

fn rules_for(config: &mut PlayConfig) {
    let _ = config.rules.set("surge.rise_seconds", RISE_S);
    let _ = config.rules.set("surge.hold_seconds", HOLD_S);
    let _ = config.rules.set("surge.fall_seconds", FALL_S);
}

/// How long before a tsunami's first wave people are warned in this check, and how long
/// a wave takes, in seconds.
const WARNS_S: f64 = 3.0;
const WAVE_S: f64 = 12.0;

/// Has a tsunami come in and returns how far it drew the sea back, in metres.
fn check_tsunami(physics: Box<dyn PhysicsPort>) -> Result<f64, String> {
    let coast = Coast::new()?;
    let post = Refuge {
        name: "a made-up tower".to_owned(),
        place: coast.place(60.0, -60.0),
        heading_rad: std::f64::consts::PI,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.lifeguard_posts = vec![post];
        let _ = config.rules.set("tsunami.warns_s", WARNS_S);
        let _ = config.rules.set("tsunami.wave_s", WAVE_S);
        let _ = config.rules.set("tsunami.waves", 2.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(TsunamiWave { metres: 2.0 });
    session.run("the warning", 0.5)?;
    let (told, warned) = (session.status().prompt, watch(&session));
    expect(told.contains("Tsunami advisory"), || {
        format!("the player was not warned: {told:?}")
    })?;
    expect(warned.tsunamis == 1 && warned.rise_m == 0.0, || {
        format!("the sea should be at its level yet: {warned:?}")
    })?;
    let wails = |session: &Session| super::sound::said(session, NoiseKind::CoastSiren);
    expect(wails(&session) == 1, || {
        format!("the siren wailed {} times at once", wails(&session))
    })?;
    let before_m = session.status().sea_level_m;
    let mut shown_m = before_m;
    let (mut least_m, mut most_m) = (0.0_f64, 0.0_f64);
    let parts = 60;
    for _ in 0..parts {
        session.run(
            "the waves coming",
            (WARNS_S + 2.0 * WAVE_S) / f64::from(parts),
        )?;
        let rise_m = watch(&session).rise_m;
        (least_m, most_m) = (least_m.min(rise_m), most_m.max(rise_m));
        shown_m = shown_m.min(session.status().sea_level_m);
    }
    expect((3..=8).contains(&wails(&session)), || {
        format!("the siren wailed {} times", wails(&session))
    })?;
    expect(least_m < -0.8 && (1.8..2.01).contains(&most_m), || {
        format!("the sea went from {least_m:.2} m to {most_m:.2} m")
    })?;
    expect(before_m - shown_m > 0.8, || {
        format!("the sea is shown at {shown_m:.2} m, and at {before_m:.2} m before")
    })?;
    let after = watch(&session);
    expect(after.rise_m == 0.0, || {
        format!("the sea did not go back to its level: {after:?}")
    })?;
    Ok(-least_m)
}

/// Floods the beach on the adapters `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_surge(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SurgeReport, String> {
    use PlayerActivity::{OnFoot, Swimming};
    let mut session = Session::start(physics(), Coast::new()?, rules_for)?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "walking down the beach", WAIT_AT_M, 1.5, 60.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    let waiting = session.run("waiting on the sand", 1.0)?;
    let shown_before_m = session.status().sea_level_m;
    expect(waiting.activity == OnFoot, || {
        format!("the player is not standing on the beach: {waiting:?}")
    })?;
    expect(watch(&session) == SurgeWatch::default(), || {
        format!("there is a surge nobody asked for: {:?}", watch(&session))
    })?;

    // The sea comes up.
    ask(&mut session, ASKED_M)?;
    session.run("the surge beginning", 0.5)?;
    let begun = watch(&session);
    expect(
        begun.surges == 1 && (begun.peak_m - ASKED_M).abs() < 1e-9,
        || format!("a surge was asked for and did not begin: {begun:?}"),
    )?;
    let told = session.status().prompt;
    expect(told.contains("sea is rising"), || {
        format!("the player was not told the sea is rising: {told:?}")
    })?;
    let from = session.frames;
    session.until("being lifted off the sand", RISE_S + 2.0, |m| {
        m.activity == Swimming
    })?;
    let afloat_at = session.frames;
    let rising = watch(&session);
    expect(rising.rise_m > 1.0, || {
        format!("a swimmer on the beach, but the sea is not shown risen: {rising:?}")
    })?;

    // Another is not begun while this one is under way.
    ask(&mut session, 1.0)?;
    let high = session.run("the sea rising to its height", RISE_S)?;
    let at_height = watch(&session);
    expect(
        at_height.surges == 1 && (at_height.rise_m - ASKED_M).abs() < 0.05,
        || format!("the sea should stand {ASKED_M} m over its level: {at_height:?}"),
    )?;
    let shown_m = f64::from(session.status().sea_level_m - shown_before_m);
    expect((shown_m - ASKED_M).abs() < 0.1, || {
        format!("the sea is drawn {shown_m:.2} m higher, not {ASKED_M} m")
    })?;
    expect(
        high.activity == Swimming && high.height_m > waiting.height_m + LIFTED_M,
        || format!("the swimmer did not rise with the sea: {waiting:?} then {high:?}"),
    )?;
    // The land is to the north, and the water runs in over it.
    let carried_in_m = high.north_m - waiting.north_m;
    expect(carried_in_m > CARRIED_M, || {
        format!("the current carried the swimmer {carried_in_m:.1} m inland")
    })?;

    // And goes back.
    let down = session.until("the sea going back", HOLD_S + FALL_S + 4.0, |m| {
        m.activity == OnFoot
    })?;
    let down_at = session.frames;
    session.run("the surge ending", FALL_S + 1.0)?;
    let after = watch(&session);
    expect(after.surges == 1 && after.rise_m == 0.0, || {
        format!("the sea did not go back to its level: {after:?}")
    })?;
    let told = session.status().prompt;
    expect(told.contains("gone back"), || {
        format!("the player was not told the sea has gone back: {told:?}")
    })?;
    let stood = session.run("standing on the sand again", 0.5)?;
    expect(
        stood.activity == OnFoot && stood.clearance_m.abs() < 0.3,
        || format!("the player is not back on the sand: {stood:?}"),
    )?;
    expect(session.status().health > 0.99, || {
        "the surge hurt someone who only floated".to_owned()
    })?;
    let frames = session.frames;

    // Switched off, asking does nothing.
    let mut dry = Session::start(physics(), Coast::new()?, |config| {
        rules_for(config);
        let _ = config.rules.set("surge.enabled", 0.0);
    })?;
    dry.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    ask(&mut dry, ASKED_M)?;
    dry.run("nothing happening", 2.0)?;
    expect(watch(&dry).surges == 0, || {
        format!("a surge began with surges switched off: {:?}", watch(&dry))
    })?;

    let drew_back_m = check_tsunami(physics())?;

    // In a town the people run.
    let mut town = Session::start(physics(), Coast::with_town()?, rules_for)?;
    town.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    town.run("the street filling", 2.0)?;
    ask(&mut town, ASKED_M)?;
    town.run("the surge beginning", 0.5)?;
    let people_ran = watch(&town).people_ran;
    expect(people_ran >= 1, || {
        format!("nobody ran from the rising sea: {:?}", watch(&town))
    })?;

    Ok(SurgeReport {
        rise_m: at_height.rise_m,
        afloat_after_s: f64::from(afloat_at - from) / super::RATE_HZ,
        afloat_for_s: f64::from(down_at - afloat_at) / super::RATE_HZ,
        carried_in_m,
        moved_m: down.distance_m(&waiting),
        people_ran,
        drew_back_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_surge_floats_someone_off_the_beach_and_sets_them_down_again() {
        let report = check_surge(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.afloat_for_s > 6.0, "{report:?}");
    }
}
