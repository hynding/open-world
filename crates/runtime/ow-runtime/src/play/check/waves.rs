//! The headless check of waves.
//!
//! A player swims out into a swell, is lifted and lowered by it, gets into
//! the boat and takes it out over deeper water. At every moment the boat
//! must lie on the sea that the client is told to draw. A second session
//! under a storm must have higher waves than one on an ordinary day.

use super::traversal::walk_to;
use super::{Coast, Session, coast_height_m, expect};
use crate::sea::{sea_map, swell_trains, waves};
use ow_ocean::Ocean;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_weather::WeatherKind;

/// Where the boat is moored, in metres north of the start.
const BOAT_NORTH_M: f64 = -78.0;
/// The height of the swell in the check, in metres.
const SWELL_M: f64 = 2.0;
/// How far the boat may be from the water it lies on, in metres: a hull
/// takes a moment to rise.
const ON_THE_WATER_M: f64 = 0.12;

/// What the check of waves measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WavesReport {
    /// How far a swimmer was lifted from the lowest to the highest, in
    /// metres.
    pub swimmer_rose_m: f64,
    /// How far the boat was, in metres.
    pub boat_rose_m: f64,
    /// The farthest the boat was from the water drawn under it, in metres.
    pub apart_m: f64,
    /// The height of the waves on an ordinary day, in metres.
    pub ordinary_m: f64,
    /// The height of the waves in a storm, in metres.
    pub storm_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Steps the session for some seconds and gives the lowest and the highest
/// the player was, and the farthest from the sea the client would draw.
fn ride(session: &mut Session, seconds: f64) -> Result<(f64, f64, f64), String> {
    let trains = swell_trains();
    let mut sea = Ocean::calm(0.0);
    let (mut low, mut high, mut apart) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
    for _ in 0..(seconds * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let status = session.status();
        sea.waves = waves(&trains, f64::from(status.wave_height_m));
        let at = session.coast.place(moment.east_m, moment.north_m);
        let (east, north) = sea_map(at);
        let now = status.tick as f64 / super::RATE_HZ;
        let water_m = sea.height_over_m(east, north, now, -coast_height_m(moment.north_m));
        low = low.min(moment.height_m);
        high = high.max(moment.height_m);
        apart = apart.max((moment.height_m - water_m).abs());
    }
    Ok((low, high, apart))
}

/// Swims and sails in a swell on the adapters `physics` makes and reports
/// how it went, or says what went wrong.
pub fn check_waves(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WavesReport, String> {
    use PlayerActivity::{Boating, OnFoot, Swimming};
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        for (name, value) in [
            ("sea.waves", 1.0),
            ("sea.swell_m", SWELL_M),
            ("weather.wind_scale", 0.0),
        ] {
            let _ = config.rules.set(name, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let told_m = f64::from(session.status().wave_height_m);
    expect((told_m - SWELL_M).abs() < 0.01, || {
        format!("the player is told of waves of {told_m:.2} m, not {SWELL_M:.2} m")
    })?;
    walk_to(&mut session, "swimming out", (0.0, BOAT_NORTH_M), 2.0, 60.0)?;
    let (low, high, _) = ride(&mut session, 15.0)?;
    let swimmer_rose_m = high - low;
    expect(session.status().activity == Swimming, || {
        "the player should be afloat beside the boat".to_owned()
    })?;
    expect((0.2..SWELL_M * 1.5).contains(&swimmer_rose_m), || {
        format!("the swell moved a swimmer {swimmer_rose_m:.2} m up and down")
    })?;

    // The water has drifted them along the shore meanwhile.
    walk_to(
        &mut session,
        "swimming back to the boat",
        (0.0, BOAT_NORTH_M),
        2.0,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the boat", 3.0, |m| m.activity == Boating)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = std::f32::consts::PI;
    });
    session.until("heading out", 60.0, |m| m.north_m < -140.0)?;
    session.set(|input| input.forward = 0.0);
    let (low, high, apart_m) = ride(&mut session, 20.0)?;
    let boat_rose_m = high - low;
    expect((0.5..SWELL_M * 1.5).contains(&boat_rose_m), || {
        format!("the swell moved the boat {boat_rose_m:.2} m up and down")
    })?;
    expect(apart_m < ON_THE_WATER_M, || {
        format!("the boat was {apart_m:.2} m off the water drawn under it")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut height = |kind: WeatherKind| -> Result<f64, String> {
        let mut session = Session::start(physics(), Coast::new()?, |config| {
            let _ = config.rules.set("sea.waves", 1.0);
            let _ = config.rules.set("weather.fixed", f64::from(kind.number()));
        })?;
        session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
        frames += session.frames;
        Ok(f64::from(session.status().wave_height_m))
    };
    let ordinary_m = height(WeatherKind::Clear)?;
    let storm_m = height(WeatherKind::Storm)?;
    expect(ordinary_m > 0.3 && storm_m > ordinary_m * 1.5, || {
        format!("waves of {ordinary_m:.2} m on a clear day and {storm_m:.2} m in a storm")
    })?;

    Ok(WavesReport {
        swimmer_rose_m,
        boat_rose_m,
        apart_m,
        ordinary_m,
        storm_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_swell_lifts_swimmers_and_the_boat_as_it_is_drawn() {
        let report = check_waves(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.storm_m > report.ordinary_m, "{report:?}");
    }
}
