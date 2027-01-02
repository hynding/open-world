//! The headless check of the sailing dinghy.
//!
//! A player swims out to the dinghy moored beside the boat, sails it across
//! the wind, turns it into the wind, where it stops, and on through it to sail
//! back on the other side, lets the sail fly and goes over the side.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, Moment, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// Where the dinghy is moored in the made-up sea, in metres east and north of
/// the start.
const MOORED_AT_M: (f64, f64) = (-14.0, -80.0);
/// How far off the wind it is sailed, in radians: straight across it, and as
/// near to it as the sail still draws well.
const ACROSS_RAD: f64 = 1.6;
const CLOSE_RAD: f64 = 0.9;
/// How long each leg takes, in seconds.
const LEG_S: f64 = 18.0;

/// What the check of the dinghy measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SailReport {
    /// The wind there was, in metres per second.
    pub wind_m_s: f64,
    /// How fast it went across the wind, in metres per second.
    pub across_m_s: f64,
    /// How far it gained to windward sailing close to the wind on both sides,
    /// in metres.
    pub gained_m: f64,
    /// How fast it still went with its bow in the wind, in metres per second.
    pub in_irons_m_s: f64,
}

/// Steers a heading `off_wind_rad` clockwise from where the wind comes from
/// for a while.
pub(super) fn steer(
    session: &mut Session,
    what: &str,
    off_wind_rad: f64,
    seconds: f64,
) -> Result<Moment, String> {
    let mut last = None;
    for _ in 0..(seconds * 4.0) as u32 {
        let wanted = session.status().weather.wind_from_rad() + off_wind_rad;
        let off = ow_math::wrap_angle(wanted - session.facing_rad());
        session.set(|input| input.right = (off * 2.0).clamp(-1.0, 1.0) as f32);
        last = Some(session.run(what, 0.25)?);
    }
    session.set(|input| input.right = 0.0);
    last.ok_or_else(|| format!("nothing was seen while {what}"))
}

/// Sails the dinghy on `physics` and reports what happened, or says what went
/// wrong.
pub fn check_sail(physics: Box<dyn PhysicsPort>) -> Result<SailReport, String> {
    use PlayerActivity::{OnFoot, Sailing, Swimming};
    let mut session = Session::start(physics, Coast::new()?, |config| {
        // A day with a good breeze.
        let rain = f64::from(WeatherKind::Rain.number());
        let _ = config.rules.set("weather.fixed", rain);
        // The seaplane is moored just where the reach across the wind goes.
        let _ = config.rules.set("floats.present", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (east_m, north_m) = MOORED_AT_M;
    let beside = (east_m, north_m + 2.0);
    walk_to(
        &mut session,
        "swimming out to the dinghy",
        beside,
        1.5,
        240.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let aboard = session.until("getting into the dinghy", 3.0, |m| m.activity == Sailing)?;
    drawn_as(&aboard, StandIn::Dinghy)?;
    session.run("taking the tiller", 0.2)?;
    expect(session.riders() == 1, || {
        format!("{} people are drawn at a tiller", session.riders())
    })?;
    let weather = session.status().weather;
    let wind_m_s = weather.wind_speed_m_s();
    expect(wind_m_s > 2.0, || {
        format!("there is no wind to sail by: {wind_m_s:.1} m/s")
    })?;

    session.set(|input| input.forward = 1.0);
    // Off the wind on the side of the open sea, which is to the south.
    let from_rad = weather.wind_from_rad();
    let side = if (from_rad + ACROSS_RAD).cos() < 0.0 {
        1.0
    } else {
        -1.0
    };
    let across = steer(
        &mut session,
        "sailing across the wind",
        side * ACROSS_RAD,
        LEG_S,
    )?;
    expect(
        across.activity == Sailing && across.speed_m_s > wind_m_s * 0.3,
        || format!("it does not sail across a wind of {wind_m_s:.1} m/s: {across:?}"),
    )?;
    let to_windward = |a: &Moment, b: &Moment| {
        let (sin, cos) = from_rad.sin_cos();
        (b.east_m - a.east_m) * sin + (b.north_m - a.north_m) * cos
    };
    let one = steer(
        &mut session,
        "sailing close to the wind",
        side * CLOSE_RAD,
        LEG_S,
    )?;
    let other = steer(
        &mut session,
        "sailing close to it on the other side",
        -side * CLOSE_RAD,
        LEG_S,
    )?;
    let gained_m = to_windward(&across, &other);
    expect(to_windward(&across, &one) > 2.0 && gained_m > 8.0, || {
        format!("it gains nothing to windward: {across:?}, {one:?}, {other:?}")
    })?;
    let stopped = steer(&mut session, "pointing into the wind", 0.0, LEG_S)?;
    expect(stopped.speed_m_s < 1.0, || {
        format!("it sails straight into the wind: {stopped:?}")
    })?;

    session.set(|input| input.forward = 0.0);
    session.until("lying still", 30.0, |m| m.speed_m_s < 2.0)?;
    session.set(|input| input.use_presses += 1);
    // Whoever gets off may come to stand on the deck first, and steps over the side from there.
    session.run("letting go of the tiller", 0.2)?;
    session.set(|input| input.right = 1.0);
    session.until("going over the side", 5.0, |m| m.activity == Swimming)?;
    session.set(|input| input.right = 0.0);
    session.run("swimming beside it", 0.2)?;
    expect(session.riders() == 0, || {
        "somebody is still drawn at the tiller".to_owned()
    })?;
    Ok(SailReport {
        wind_m_s,
        across_m_s: across.speed_m_s,
        gained_m,
        in_irons_m_s: stopped.speed_m_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_dinghy_sails_by_the_wind() {
        let report = check_sail(Box::new(NullPhysics::new())).unwrap();
        assert!(report.across_m_s > report.in_irons_m_s, "{report:?}");
    }
}
