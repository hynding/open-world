//! The headless check of what a player is told is heard.
//!
//! The player gets into the car and drives through a fence. They must be
//! told of the door, of the engine being started, and of the fence as it
//! breaks where it stands, and of nothing breaking before that.

use super::fence::{FENCE_NORTH_M, set_off};
use super::{Coast, Session, expect, lock};
use crate::play::NoiseWatch;
use ow_destruction::Material;
use ow_port_physics::PhysicsPort;
use ow_sound::NoiseKind;

/// How far from where the fence stands it may be heard to break, in metres:
/// half its length and what the car carries along.
const BREAKS_WITHIN_M: f64 = 15.0;

/// What the check of what is heard measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundReport {
    /// How many noises the player was told of.
    pub told: usize,
    /// How far from the middle of the fence the nearest of it was heard to
    /// break, in metres.
    pub fence_m: f64,
    /// The loudest noise, as it is a metre away, in decibels.
    pub loudest_db: f32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Gets into a car and drives through a fence on the adapter `physics`, and
/// reports what was heard, or says what went wrong.
pub fn check_sound(physics: Box<dyn PhysicsPort>) -> Result<SoundReport, String> {
    let mut coast = Coast::new()?;
    coast.fence_north_m = Some(FENCE_NORTH_M);
    let fence = coast.place(super::SAPLINGS_EAST_M, FENCE_NORTH_M).to_ecef();
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    set_off(&mut session)?;
    session.until("driving to the fence", 60.0, |m| {
        m.north_m >= FENCE_NORTH_M - 6.0
    })?;
    let count = |session: &Session, kind: NoiseKind| {
        lock(&session.shared)
            .noises
            .iter()
            .filter(|noise| noise.kind == kind)
            .count()
    };
    for kind in [NoiseKind::Door, NoiseKind::Starter] {
        let times = count(&session, kind);
        expect(times == 1, || {
            format!("{kind:?} was heard {times} times on getting in")
        })?;
    }
    let broke = NoiseKind::Broke(Material::Wood);
    expect(count(&session, broke) == 0, || {
        "wood was heard to break before the car came to the fence".to_owned()
    })?;
    session.until("driving through the fence", 10.0, |m| {
        m.north_m >= FENCE_NORTH_M + 5.0
    })?;
    session.run("the last of it falling", 1.0)?;
    let made: u32 = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<NoiseWatch>())
        .map_or(0, |watch| watch.made.values().sum());
    let shared = lock(&session.shared);
    let report = SoundReport {
        told: shared.noises.len(),
        fence_m: shared
            .noises
            .iter()
            .filter(|noise| noise.kind == broke)
            .map(|noise| noise.at.distance(fence))
            .fold(f64::INFINITY, f64::min),
        loudest_db: shared
            .noises
            .iter()
            .map(|noise| noise.level_db())
            .fold(f32::NEG_INFINITY, f32::max),
        frames: session.frames,
    };
    expect(report.fence_m < BREAKS_WITHIN_M, || {
        format!("the fence should be heard to break where it stands: {report:?}")
    })?;
    expect(report.told <= made as usize, || {
        format!("the player heard more than the {made} noises there were: {report:?}")
    })?;
    Ok(report)
}

/// How many noises of a kind the server has said there were.
pub(super) fn said(session: &Session, kind: ow_sound::NoiseKind) -> u32 {
    let watch: NoiseWatch = super::strike::resource(session);
    watch.made.get(&kind).copied().unwrap_or(0)
}

/// Says what is amiss unless each of these was heard in a server's world.
pub(super) fn were_heard(
    world: &ow_entity::World,
    kinds: &[ow_sound::NoiseKind],
) -> Result<(), String> {
    let watch = world.resource::<NoiseWatch>();
    let is_missed =
        |kind: &&ow_sound::NoiseKind| watch.is_none_or(|it| !it.made.contains_key(*kind));
    let missed: Vec<_> = kinds.iter().filter(is_missed).collect();
    expect(missed.is_empty(), || format!("nobody heard {missed:?}"))
}

/// Says what is amiss unless one of these was heard in a session with one player.
pub(super) fn one_heard_in(session: &Session, kinds: &[ow_sound::NoiseKind]) -> Result<(), String> {
    let heard = kinds.iter().any(|kind| said(session, *kind) > 0);
    expect(heard, || format!("nobody heard any of {kinds:?}"))
}

/// Says what is amiss unless each of these was heard in a session with one player.
pub(super) fn heard_in(session: &Session, kinds: &[ow_sound::NoiseKind]) -> Result<(), String> {
    let server = session.simulation.server().ok_or("there is no server")?;
    were_heard(server.world(), kinds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_hears_the_door_the_engine_and_the_fence() {
        let report = check_sound(Box::new(NullPhysics::new())).unwrap();
        assert!(report.told >= 3, "{report:?}");
    }
}
