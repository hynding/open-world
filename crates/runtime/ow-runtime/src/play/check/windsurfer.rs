//! The headless check of the windsurfing board.
//!
//! A player swims out to the board moored past the paddleboard, pulls its sail
//! up, goes across the wind until the board skims, and lets go of the sail,
//! and the board lies still again.

use super::sail::steer;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// Where the board is moored in the made-up sea, in metres east and north of
/// the start.
const MOORED_AT_M: (f64, f64) = (27.0, -80.0);
/// How far off the wind it is sailed, in radians: a little against it, for the wind is off the
/// sea and the boat is moored on the way along the shore.
const ACROSS_RAD: f64 = 1.4;

/// What the check of the windsurfing board measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindsurferReport {
    /// The wind there was, in metres per second.
    pub wind_m_s: f64,
    /// How fast it went across the wind, in metres per second.
    pub across_m_s: f64,
}

/// Goes windsurfing on `physics` and reports what happened, or says what went
/// wrong.
pub fn check_windsurfer(physics: Box<dyn PhysicsPort>) -> Result<WindsurferReport, String> {
    use PlayerActivity::{OnFoot, Swimming, Windsurfing};
    let mut session = Session::start(physics, Coast::new()?, |config| {
        // A day with a good breeze.
        let rain = f64::from(WeatherKind::Rain.number());
        let _ = config.rules.set("weather.fixed", rain);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (east_m, north_m) = MOORED_AT_M;
    let beside = (east_m + 1.5, north_m + 1.0);
    walk_to(
        &mut session,
        "swimming out to the windsurfing board",
        beside,
        1.2,
        240.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let up = session.until("pulling the sail up", 3.0, |m| m.activity == Windsurfing)?;
    drawn_as(&up, StandIn::WindBoardSailed)?;

    let weather = session.status().weather;
    let wind_m_s = weather.wind_speed_m_s();
    session.set(|input| input.forward = 1.0);
    // Off the wind on the side of the open sea, which is to the south.
    let north = |side: f64| (weather.wind_from_rad() + side * ACROSS_RAD).cos();
    let side = if north(1.0) < north(-1.0) { 1.0 } else { -1.0 };
    let across = steer(
        &mut session,
        "sailing a board across the wind",
        side * ACROSS_RAD,
        15.0,
    )?;
    expect(
        across.activity == Windsurfing && across.speed_m_s > wind_m_s * 0.4,
        || format!("a board is slow in a wind of {wind_m_s:.1} m/s: {across:?}"),
    )?;
    session.set(|input| input.forward = 0.0);
    session.until("lying still on a board", 40.0, |m| m.speed_m_s < 1.5)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting off a board", 5.0, |m| m.activity == Swimming)?;
    Ok(WindsurferReport {
        wind_m_s,
        across_m_s: across.speed_m_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_windsurfing_board_goes_with_the_wind_on_the_null_physics() {
        let report = check_windsurfer(Box::new(NullPhysics::new())).unwrap();
        assert!(report.across_m_s > 2.0, "{report:?}");
    }
}
