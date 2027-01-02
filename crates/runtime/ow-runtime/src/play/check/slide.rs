//! The headless check of landslides.
//!
//! In the dry nothing comes down. After days of a storm the bank by the
//! made-up road does by itself: earth and stones lie in the road, the player is
//! told, and cars wait or go round. It is cleared once the player has gone.

use super::strike::resource;
use super::traversal::walk_to;
use super::{BUS_ROAD_EAST_M, BUS_ROAD_WIDTH_M, Coast, Session, expect};
use crate::play::{SlideWatch, Slip};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_weather::WeatherKind;

/// The longest it may take until a bank comes down in the storm, in seconds.
const DOWN_WITHIN_S: u32 = 60;
/// How long the stones are given to come to rest, in seconds.
const REST_S: f64 = 12.0;

/// What the check of landslides measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideReport {
    /// How much it had rained when the bank came down, in millimetres.
    pub rain_mm: f64,
    /// How many stones came with it.
    pub stones: usize,
    /// How many of them came to lie on the road.
    pub on_the_road: usize,
    /// How far across the road mud lies in the end, in metres.
    pub mud_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has a bank come down on `physics` and reports how it went, or says what
/// went wrong.
pub fn check_slide(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SlideReport, String> {
    let start = |weather: WeatherKind, an_hour: f64| {
        let mut session = Session::start(physics(), Coast::with_bank()?, |config| {
            for (rule, value) in [
                ("weather.fixed", f64::from(weather.number())),
                ("slide.an_hour", an_hour),
                ("slide.lies_for_s", 30.0),
                ("slide.mud_from_mm", 10.0),
                ("ecology.plants", 0.0),
                ("traffic.parked_share", 0.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        Ok::<Session, String>(session)
    };
    // A thousand an hour, if it only rained.
    let mut dry = start(WeatherKind::Clear, 1_000.0)?;
    dry.run("a dry day", 15.0)?;
    let none: SlideWatch = resource(&dry);
    expect(none.slides == 0 && none.rain_mm == 0.0, || {
        format!("a bank came down in the dry: {none:?}")
    })?;
    let mut frames = dry.frames;
    drop(dry);

    let mut session = start(WeatherKind::Storm, 1_000.0)?;
    let mut watch = SlideWatch::default();
    for _ in 0..DOWN_WITHIN_S {
        session.run("the storm", 1.0)?;
        watch = resource(&session);
        if watch.slides > 0 {
            break;
        }
    }
    let rain_mm = watch.rain_mm;
    expect(watch.slides > 0 && rain_mm > 40.0, || {
        format!("no bank came down in the storm: {watch:?}")
    })?;
    let told = session.status().prompt;
    expect(told.contains("landslide"), || {
        format!("the player is not told: {told:?}")
    })?;
    // Mud runs out over the road, and has come to rest after a while.
    session.run("the mud beginning to run", 4.0)?;
    let begins: SlideWatch = resource(&session);
    session.run("the mud running on", 45.0)?;
    let rests: SlideWatch = resource(&session);
    let out_m = |watch: &SlideWatch| watch.mud.first().map_or(0.0, |(_, (_, deep_m))| *deep_m);
    let mud_m = out_m(&rests);
    expect(out_m(&begins) > 0.0 && mud_m > out_m(&begins) + 2.0, || {
        format!("no mud runs out: {:?}, then {:?}", begins.mud, rests.mud)
    })?;
    frames += session.frames;
    drop(session);

    // One by itself, to see where it goes.
    let mut session = start(WeatherKind::Clear, 0.0)?;
    session
        .simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Slip);
    session.run("the bank coming down", REST_S)?;
    let lies: SlideWatch = resource(&session);
    expect(lies.slides == 1 && lies.heaps.len() == 1, || {
        format!("not one bank came down when it was asked to: {lies:?}")
    })?;
    session.run("the stones lying", 1.0)?;
    let after: SlideWatch = resource(&session);
    let places: Vec<_> = lies.stones.iter().map(|(at, _)| *at).collect();
    let still = lies.stones.iter().zip(&after.stones);
    let moved = still
        .filter(|(before, now)| before.0.to_ecef().distance(now.0.to_ecef()) > 0.3)
        .count();
    expect(moved <= 1, || {
        format!("{moved} stones do not come to rest: {after:?}")
    })?;
    let half_m = f64::from(BUS_ROAD_WIDTH_M) * 0.5;
    let on_the_road = session
        .around(&places)
        .iter()
        .filter(|(east_m, _)| (east_m - BUS_ROAD_EAST_M).abs() < half_m)
        .count();
    expect(lies.mud.is_empty(), || {
        format!("mud runs in the dry: {:?}", lies.mud)
    })?;
    expect(places.len() >= 5 && on_the_road >= 2, || {
        format!(
            "the road is clear: {on_the_road} of {:?}",
            session.around(&places)
        )
    })?;

    // It is cleared after its time, though not while the player is near.
    session.run("the slide lying there", 30.0)?;
    let there: SlideWatch = resource(&session);
    expect(there.heaps.len() == 1, || {
        format!("it was cleared before the player's eyes: {there:?}")
    })?;
    walk_to(&mut session, "walking off", (330.0, 40.0), 5.0, 240.0)?;
    session.run("nobody being near", 1.0)?;
    let gone: SlideWatch = resource(&session);
    expect(gone.heaps.is_empty() && gone.stones.is_empty(), || {
        format!("it was never cleared: {gone:?}")
    })?;
    frames += session.frames;
    Ok(SlideReport {
        rain_mm,
        stones: places.len(),
        on_the_road,
        mud_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_bank_comes_down_after_days_of_rain() {
        let report = check_slide(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.on_the_road >= 2, "{report:?}");
    }
}
