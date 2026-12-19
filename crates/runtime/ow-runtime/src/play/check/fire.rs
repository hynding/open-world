//! The headless fire check.
//!
//! A grove stands on the made-up coast with one tree well apart from it
//! and one beside the player. On a hot, dry, windy day a tree in the
//! grove is set alight: the fire must pass through the grove, leave the
//! tree that stands apart alone, burn trees out to black trunks, and do
//! the same again in a second session with the same seed. A tree lit
//! beside the player must hurt them. In a storm a lit tree must go out.

use super::{Coast, Session, expect, lock};
use crate::play::{DamageWatch, Ignite, PlayConfig};
use ow_destruction::DamageBook;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_weather::WeatherKind;

/// How far north of the start the middle of the grove is, in metres.
const GROVE_NORTH_M: f64 = 70.0;
/// How long the fire is watched for, in seconds.
const WATCH_S: f64 = 150.0;
/// How long a tonne of the readiest fuel burns in the check, in seconds:
/// short, so that trees burn out while the check watches.
const BURN_SECONDS: f64 = 30.0;

/// What the fire check measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FireReport {
    /// The most trees that were burning at once.
    pub most_burning: usize,
    /// How many trees had burnt out when the watch ended.
    pub burnt_out: usize,
    /// How many of the grove's trees the fire had reached by then.
    pub reached: usize,
    /// The share of their health the player lost standing by a burning
    /// tree for three seconds, 0 to 1.
    pub health_lost: f64,
    /// How long a tree lit in a storm stayed alight, in seconds.
    pub out_in_rain_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> DamageWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<DamageWatch>())
        .cloned()
        .unwrap_or_default()
}

fn told(session: &Session) -> DamageBook {
    lock(&session.shared).damage.clone()
}

fn ignite(session: &mut Session, east_m: f64, north_m: f64) -> Result<(), String> {
    let at = session.coast.place(east_m, north_m);
    session
        .simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Ignite { at, within_m: 4.0 });
    Ok(())
}

fn weather(config: &mut PlayConfig, kind: WeatherKind) {
    // The names are the model's own, so setting them cannot fail.
    let _ = config.rules.set("weather.fixed", f64::from(kind.number()));
    let _ = config.rules.set("fire.burn_seconds", BURN_SECONDS);
}

/// One session on a hot dry windy day with a tree in the grove lit:
/// what was not as built at the end, the most trees alight at once, and
/// the session, still running.
fn burn_the_grove(physics: Box<dyn PhysicsPort>) -> Result<(Session, DamageBook, usize), String> {
    let mut coast = Coast::new()?;
    coast.grove_north_m = Some(GROVE_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        weather(config, WeatherKind::SantaAna);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the world settling", 1.0)?;
    ignite(&mut session, 0.0, GROVE_NORTH_M)?;
    let mut most = 0;
    for _ in 0..(WATCH_S * super::RATE_HZ) as u32 {
        session.step()?;
        most = most.max(watch(&session).burning);
    }
    session.run("the player being told", 1.5)?;
    let book = told(&session);
    Ok((session, book, most))
}

/// Burns a grove on `physics` and reports what happened, or says what
/// went wrong. `physics` is asked for an adapter three times.
pub fn check_fire(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FireReport, String> {
    let (mut session, book, most_burning) = burn_the_grove(physics())?;
    let seen = watch(&session);
    let grove = (super::GROVE_SIDE * super::GROVE_SIDE) as usize;
    let reached = book.len();
    expect(most_burning >= 5 && reached >= 8, || {
        format!(
            "the fire did not pass through the grove: {most_burning} alight at most, {reached} \
             reached, {seen:?}"
        )
    })?;
    expect(seen.burnt_out >= 1, || {
        format!("no tree burnt out in {WATCH_S} s: {seen:?}")
    })?;
    // The tree that stands apart is the one after the grove's in its
    // tile's list or in another tile's; either way nothing past the
    // grove may be touched.
    expect(reached <= grove, || {
        format!("the fire reached {reached} trees, more than the grove's {grove}")
    })?;
    let apart = session
        .coast
        .place(super::GROVE_APART_EAST_M, GROVE_NORTH_M);
    let spared = !book.tiles().any(|(tile, damage)| {
        tile.bounds()
            .contains(apart.latitude_rad, apart.longitude_rad)
            && damage.iter().any(|(key, _)| key.index as usize >= grove)
    });
    expect(spared, || {
        "the fire reached the tree that stands apart".to_owned()
    })?;

    // Lit beside the player, a tree hurts them.
    let before = session.run("standing by", 0.5)?;
    ignite(
        &mut session,
        super::GROVE_BESIDE_START_M.0,
        super::GROVE_BESIDE_START_M.1,
    )?;
    let after = session.run("standing by a burning tree", 4.0)?;
    let health_lost = before.health - after.health;
    expect(health_lost > 0.05, || {
        format!(
            "standing by a burning tree cost no health: {} then {}",
            before.health, after.health
        )
    })?;
    let mut frames = session.frames;
    drop(session);

    // The same seed burns the same way.
    let (again, book_again, most_again) = burn_the_grove(physics())?;
    expect(book_again == book && most_again == most_burning, || {
        format!(
            "the same session burnt differently the second time: {} then {} things not as built",
            book.len(),
            book_again.len()
        )
    })?;
    frames += again.frames;
    drop(again);

    // In a storm a lit tree goes out.
    let mut coast = Coast::new()?;
    coast.grove_north_m = Some(GROVE_NORTH_M);
    let mut wet = Session::start(physics(), coast, |config| {
        weather(config, WeatherKind::Storm);
    })?;
    wet.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    wet.run("the world settling", 1.0)?;
    ignite(&mut wet, 0.0, GROVE_NORTH_M)?;
    let started = wet.frames;
    wet.run("the rain falling on it", 6.0)?;
    let rained = watch(&wet);
    expect(rained.burning == 0 && rained.burnt_out == 0, || {
        format!("a tree lit in a storm kept burning: {rained:?}")
    })?;
    expect(told(&wet).is_empty(), || {
        format!(
            "a tree put out by rain is still not as built: {:?}",
            told(&wet)
        )
    })?;
    let out_in_rain_s = f64::from(wet.frames - started) / super::RATE_HZ;
    frames += wet.frames;

    Ok(FireReport {
        most_burning,
        burnt_out: seen.burnt_out,
        reached,
        health_lost,
        out_in_rain_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn fire_passes_through_a_grove_on_a_dry_wind_and_rain_puts_it_out() {
        let report = check_fire(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.most_burning >= 5, "{report:?}");
        assert!(
            report.burnt_out >= 1 && report.health_lost > 0.05,
            "{report:?}"
        );
    }
}
