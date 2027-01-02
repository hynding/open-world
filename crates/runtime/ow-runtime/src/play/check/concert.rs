//! The headless check of a concert.
//!
//! On its evening a band plays on a stage by the made-up footpath to a crowd,
//! and people who walk by join it. The player cannot walk through the stage.
//! On another day nothing is there, and once it is over and nobody is near the
//! stage is taken down.

use super::strike::resource;
use super::traversal::walk_to;
use super::{BACK_PATH_NORTH_M, Coast, Session, expect};
use crate::play::StreetWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The longest it may take until the stage is up, until someone who walks by
/// has joined the crowd, and until the stage is taken down, in seconds.
const UP_WITHIN_S: u32 = 10;
const JOINED_WITHIN_S: u32 = 300;
const DOWN_WITHIN_S: u32 = 200;

/// What the check of a concert measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConcertReport {
    /// How many people stood before the stage when it began.
    pub crowd: usize,
    /// How many of them moved to the music.
    pub dancers: usize,
    /// How many joined them from the street.
    pub joined: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Goes to a concert with the adapter `physics` makes and reports what it was
/// like, or says what went wrong.
pub fn check_concert(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ConcertReport, String> {
    use PlayerActivity::OnFoot;
    let start = |days: f64, hour: f64, goes_by: bool| {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("street.buskers", 0.0),
                ("street.markets", 0.0),
                ("street.concert_weather", 0.0),
                ("street.market_shops_least", 1.0),
                ("street.concert_days_a_week", days),
                ("street.concert_share", 1.0),
                ("time.fixed_hour", hour),
            ] {
                let _ = config.rules.set(rule, value);
            }
            if goes_by {
                // The day goes by at four minutes a second.
                for (rule, value) in [
                    ("street.concert_from_hour", 8.0),
                    ("street.concert_until_hour", 16.0),
                    ("time.speed", 240.0),
                ] {
                    let _ = config.rules.set(rule, value);
                }
            }
        })?;
        session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
        Ok::<Session, String>(session)
    };
    let mut session = start(7.0, 18.0, false)?;
    let mut watch = StreetWatch::default();
    for _ in 0..UP_WITHIN_S {
        session.run("the stage being put up", 1.0)?;
        watch = resource(&session);
        if watch.concerts > 0 {
            break;
        }
    }
    session.run("the band playing", 0.5)?;
    let (crowd, dancers) = (watch.crowd, session.dancers());
    // One of those who move is on the stage.
    expect(watch.concerts == 1 && crowd >= 12 && dancers > 12, || {
        format!("there is no concert: {watch:?}, {dancers} dance")
    })?;
    let stages = session.stages();
    let [(east_m, north_m)] = stages.as_slice() else {
        return Err(format!("not one stage is drawn: {stages:?}"));
    };
    let (east_m, north_m) = (*east_m, *north_m);

    for _ in 0..JOINED_WITHIN_S {
        watch = resource(&session);
        if watch.joined > 0 {
            break;
        }
        session.run("people walking by", 1.0)?;
    }
    expect(watch.joined > 0, || {
        format!("nobody joins the crowd: {watch:?}")
    })?;

    // Up to it from beside its end, and into it.
    for (going, to_north_m) in [("along the path", BACK_PATH_NORTH_M), ("up to it", north_m)] {
        walk_to(&mut session, going, (east_m + 7.0, to_north_m), 1.0, 90.0)
            .map_err(|fault| format!("{fault}, and the stage is at {east_m}, {north_m}"))?;
    }
    session.set(|input| {
        input.heading_rad = -std::f32::consts::FRAC_PI_2;
        input.forward = 1.0;
    });
    let stopped = session.run("walking into the stage", 4.0)?;
    session.set(|input| input.forward = 0.0);
    // An adapter without collisions has nothing that stops anyone.
    let is_solid = physics().capabilities().collisions;
    expect(!is_solid || stopped.east_m - east_m > 3.2, || {
        format!("the stage at {east_m}, {north_m} let the player through: {stopped:?}")
    })?;
    let joined = watch.joined;
    let mut frames = session.frames;

    let mut other_day = start(0.0, 18.0, false)?;
    other_day.run("a day without a concert", 3.0)?;
    let none: StreetWatch = resource(&other_day);
    expect(none.concerts == 0 && other_day.stages().is_empty(), || {
        format!("a band plays on another day: {none:?}")
    })?;
    frames += other_day.frames;

    let mut later = start(7.0, -1.0, true)?;
    later.run("the stage being put up", 3.0)?;
    let held = later.stages().len();
    expect(held == 1, || "there is no concert by day".to_owned())?;
    walk_to(&mut later, "walking off", (0.0, -40.0), 4.0, 90.0)?;
    let mut is_down = false;
    for _ in 0..DOWN_WITHIN_S {
        later.run("the stage being taken down", 1.0)?;
        is_down = later.stages().is_empty();
        if is_down {
            break;
        }
    }
    expect(is_down, || "the stage was never taken down".to_owned())?;
    frames += later.frames;
    Ok(ConcertReport {
        crowd,
        dancers,
        joined,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_band_plays_to_a_crowd_on_its_evening() {
        let report = check_concert(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.dancers > 12, "{report:?}");
    }
}
