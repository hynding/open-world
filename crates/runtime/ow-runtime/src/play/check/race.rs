//! The headless check of a race.
//!
//! On its morning people gather behind an arch beside a table of water, and then a stream of
//! them runs along a wide path and through the arch. The player joins them there, runs to the
//! turn and back, and is told their place and paid. Once a day is enough. On another day nobody races, though some run for their health.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{BACK_PATH_NORTH_M, Coast, Session, expect};
use crate::play::{FunRunWatch, RunWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// How wide the path is, in metres, and how far off the turn is.
const PATH_WIDTH_M: f32 = 4.3;
const TURN_M: f64 = 40.0;
/// The hour at which people gather for it.
const GATHERS_HOUR: f64 = 8.2;
/// How long it may take until the arch is there, in seconds.
const UP_WITHIN_S: u32 = 10;
/// Where the way from the start to the path is clear of the shop, in metres east.
const CLEAR_OF_SHOP_EAST_M: f64 = 25.0;

/// What the check of a race measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaceReport {
    /// How many people ran in it when it was looked at.
    pub racing: usize,
    /// How many waited behind the arch before it started.
    pub waiting: usize,
    /// How many ran for their health on the other day.
    pub jogging: usize,
    /// What the player was paid, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the arch is, in metres east and north of the start.
fn arch_at(session: &Session) -> Option<(f64, f64)> {
    let server = session.simulation.server()?;
    let world = server.world();
    let places: Vec<Geodetic> = world
        .iter::<Appearance>()
        .filter(|(_, look)| {
            matches!(
                look,
                Appearance::Figure {
                    kind: StandIn::RaceArch,
                    ..
                }
            )
        })
        .filter_map(|(entity, _)| world.get::<ow_math::Transform>(entity))
        .map(|transform| Geodetic::from_ecef(transform.translation))
        .collect();
    session.around(&places).first().copied()
}

/// Runs a race with the adapter `physics` makes and reports what came of it, or says what
/// went wrong.
pub fn check_race(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RaceReport, String> {
    let start = |days: f64, hour: f64| {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
        coast.footpath_width_m = PATH_WIDTH_M;
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("street.buskers", 0.0),
                ("street.markets", 0.0),
                ("street.concerts", 0.0),
                ("street.films", 0.0),
                ("run.race_weather", 0.0),
                ("run.race_days_a_week", days),
                ("run.race_one_tile_in", 1.0),
                ("run.race_turn_m", TURN_M),
                ("run.path_jogger_share", 1.0),
                ("time.fixed_hour", hour),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        Ok::<Session, String>(session)
    };
    // Before it starts they gather behind the arch, and there is water.
    let mut early = start(7.0, GATHERS_HOUR)?;
    early.run("people gathering", f64::from(UP_WITHIN_S))?;
    let gathered: FunRunWatch = resource(&early);
    expect(
        gathered.waiting >= 5 && gathered.set_out == 0 && !gathered.tables.is_empty(),
        || format!("nobody gathers before the race: {gathered:?}"),
    )?;
    let mut session = start(7.0, 9.0)?;
    let mut watch = RunWatch::default();
    for _ in 0..UP_WITHIN_S {
        session.run("the arch being put up", 1.0)?;
        watch = resource(&session);
        if watch.arches > 0 && watch.racing > 0 {
            break;
        }
    }
    let racing = watch.racing;
    expect(watch.arches == 1 && racing >= 5, || {
        format!("there is no race: {watch:?}")
    })?;
    let (east_m, north_m) = arch_at(&session).ok_or("no arch is drawn")?;

    for (going, to) in [
        ("round the shop", (CLEAR_OF_SHOP_EAST_M, BACK_PATH_NORTH_M)),
        ("along the path", (east_m + 1.5, north_m)),
    ] {
        walk_to(&mut session, going, to, 0.8, 90.0)
            .map_err(|fault| format!("{fault}, and the arch is at {east_m}, {north_m}"))?;
    }
    session.set(|input| input.forward = 0.0);
    let before = session.status().money_cents;
    session.run("standing under the arch", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("run the race"), || {
        format!("nobody asks the player in: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("the start", 0.3)?;
    walk_to(
        &mut session,
        "to the turn",
        (east_m + TURN_M + 2.0, north_m),
        1.5,
        90.0,
    )?;
    let prompt = session.status().prompt;
    expect(prompt.contains("back to the arch"), || {
        format!("the turn is not noticed: {prompt:?}")
    })?;
    walk_to(&mut session, "to the arch", (east_m, north_m), 1.5, 90.0)?;
    session.set(|input| input.forward = 0.0);
    session.run("the finish", 0.5)?;
    watch = resource(&session);
    let paid_cents = session.status().money_cents - before;
    expect(watch.finished == 1 && paid_cents >= 0, || {
        format!("the race was not finished: {watch:?}, {paid_cents} cents")
    })?;
    // Not twice in a day.
    let prompt = session.status().prompt;
    expect(!prompt.contains("run the race"), || {
        format!("the player is asked in again: {prompt:?}")
    })?;
    let mut frames = session.frames;

    let mut other_day = start(0.0, 9.0)?;
    other_day.run("a day without a race", 3.0)?;
    let none: RunWatch = resource(&other_day);
    let is_quiet = none.racing == 0 && none.arches == 0 && none.jogging > 0;
    expect(
        is_quiet && count(&other_day, StandIn::RaceArch) == 0,
        || format!("not a morning without a race: {none:?}"),
    )?;
    frames += other_day.frames;
    Ok(RaceReport {
        waiting: gathered.waiting,
        racing,
        jogging: none.jogging,
        paid_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_runs_a_race_on_the_null_engine() {
        let report = check_race(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.racing >= 5 && report.jogging >= 1, "{report:?}");
    }
}
