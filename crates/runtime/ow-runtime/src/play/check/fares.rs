//! The headless check of driving people for money.
//!
//! The player says on the phone that they drive people, gets into the car and is told of
//! somebody who wants a ride. They stop by them, are told where to, drive there and are paid.
//! Then they stop taking people, and nobody waits for them any more.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, STREET_NORTH_M, Session, expect};
use crate::play::{CabStop, CompanyWatch, FareWatch};
use ow_geo::Geodetic;
use ow_math::wrap_angle;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, OnFoot};

/// Where the two places are that somebody may want to go to, in metres east of the start.
const PLACES_EAST_M: [f64; 2] = [-75.0, 75.0];
/// How fast the player drives, in metres per second.
const DRIVES_M_S: f64 = 7.0;
/// How long a way may take, in seconds.
const WAY_S: f64 = 90.0;
/// A car slower than this, in metres per second, for so long stands against something, and backs
/// off for so long, in seconds.
const STANDS_M_S: f64 = 0.3;
const STANDS_FOR_S: f64 = 2.0;
const BACKS_FOR_S: f64 = 1.5;

/// What the check of driving people measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaresReport {
    /// What the ride paid, in cents.
    pub paid_cents: i64,
    /// How long the player waited for them to get in, in seconds.
    pub got_in_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Drives along the street until the car is as far east as a place, and stops there. The car
/// faces `heading_rad` until it moves, in radians clockwise from north.
pub(super) fn drive_to(
    session: &mut Session,
    what: &str,
    place: Geodetic,
    mut heading_rad: f64,
) -> Result<(), String> {
    let to_east_m = session.frame.to_local(place.to_ecef()).x;
    let mut stood_s = 0.0;
    for _ in 0..(WAY_S * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let left_m = to_east_m - at.east_m;
        if left_m.abs() < 5.0 {
            session.set(|input| (input.forward, input.right, input.jump) = (0.0, 0.0, true));
            session.until(what, 20.0, |m| m.speed_m_s < 0.2)?;
            session.set(|input| input.jump = false);
            return Ok(());
        }
        let wanted = (9.0 * left_m.signum()).atan2(STREET_NORTH_M - at.north_m);
        heading_rad = at
            .course_rad
            .filter(|_| at.speed_m_s > 0.5)
            .unwrap_or(heading_rad);
        let off = wrap_angle(wanted - heading_rad);
        stood_s = if at.speed_m_s < STANDS_M_S {
            stood_s + 1.0 / super::RATE_HZ
        } else {
            0.0
        };
        if stood_s > STANDS_FOR_S {
            // Against a post or a tree: back from it, and past it the next time.
            session.set(|input| (input.forward, input.right) = (-0.6, -off.signum() as f32));
            session.run("backing off", BACKS_FOR_S)?;
            stood_s = 0.0;
            heading_rad = session.facing_rad();
            continue;
        }
        session.set(|input| {
            input.right = (off * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if at.speed_m_s < DRIVES_M_S { 0.5 } else { 0.0 };
        });
    }
    Err(format!("{what} took too long"))
}

/// Chooses a line of the phone's first page.
fn on_the_phone(session: &mut Session, line: &str) -> Result<(), String> {
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let line = choice_for(&session.status(), line)?;
    choose(session, line)?;
    Ok(())
}

/// Drives somebody for money on `physics` and reports how it went, or says what went wrong.
pub fn check_fares(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FaresReport, String> {
    let coast = Coast::with_town()?;
    let stops = PLACES_EAST_M.map(|east_m| CabStop {
        name: "The corner".to_owned(),
        place: coast.place(east_m, STREET_NORTH_M),
        heading_rad: 0.0,
    });
    let mut session = Session::start(physics(), coast, |config| {
        config.cab_stops = stops.to_vec();
        for (rule, value) in [
            // The made-up street is short.
            ("fares.least_ride_m", 40.0),
            ("fares.least_away_m", 15.0),
            ("law.sought_at", 1_000.0),
            ("strike.stands_ground_above", 2.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town waking", 1.0)?;
    on_the_phone(&mut session, "Drive people")?;
    super::traversal::walk_to(&mut session, "walking to the car", (1.5, 7.0), 0.5, 60.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 3.0, |m| m.activity == Driving)?;

    // Whoever wants a ride is told of.
    let mut waited_s = 0.0;
    let waits_at = loop {
        if let Some(place) = resource::<FareWatch>(&session).waits_at {
            break place;
        }
        expect(waited_s < 60.0, || "nobody wanted a ride".to_owned())?;
        session.run("waiting for somebody who wants a ride", 0.5)?;
        waited_s += 0.5;
    };
    session.run("being told", 0.1)?;
    let told = session.status();
    let is_told = told.scenario_text.starts_with("Pick up ")
        || told.scenario_text.starts_with("Stop here to let ");
    expect(is_told, || {
        format!("where they wait is not told: {:?}", told.scenario_text)
    })?;
    drive_to(&mut session, "driving to them", waits_at, 0.0)?;
    let mut got_in_s = 0.0;
    let goes_to = loop {
        if let Some(place) = resource::<FareWatch>(&session).goes_to {
            break place;
        }
        expect(got_in_s < 40.0, || {
            let company: CompanyWatch = resource(&session);
            format!("they did not get in: {:?} {company:?}", session.status())
        })?;
        session.run("them getting in", 0.5)?;
        got_in_s += 0.5;
    };
    let had_cents = session.status().money_cents;
    drive_to(&mut session, "driving them", goes_to, 0.0)?;
    session.run("them paying", 1.0)?;
    let watch: FareWatch = resource(&session);
    let paid_cents = session.status().money_cents - had_cents;
    let company: CompanyWatch = resource(&session);
    expect(
        watch.rides == 1 && paid_cents >= 310 && company.in_cars == 0,
        || format!("the ride paid {paid_cents} cents: {watch:?} {company:?}"),
    )?;
    let said = session.status().prompt;
    expect(said.contains("Here is $"), || {
        format!("whoever got out said {said:?}")
    })?;

    // No more of it.
    on_the_phone(&mut session, "Stop driving people")?;
    session.run("driving on alone", 8.0)?;
    let watch: FareWatch = resource(&session);
    let company: CompanyWatch = resource(&session);
    expect(watch.waits_at.is_none() && company.along.is_empty(), || {
        format!("somebody still waits: {watch:?}")
    })?;
    Ok(FaresReport {
        paid_cents,
        got_in_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_drives_somebody_for_money_on_the_null_engine() {
        let report = check_fares(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.got_in_s < 40.0, "{report:?}");
    }
}
