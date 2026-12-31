//! The headless check of standing on the roof of a car that somebody drives.
//!
//! One player climbs up on a car and another takes its wheel. While it pulls away,
//! turns and slows the one on the roof must stay on the spot where they stand. They
//! jump and come down on the roof again. A hard stop then throws them off.

use super::together::{Table, table};
use super::{RATE_HZ, expect, lock};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, PlayerInput};

/// Where the car beside the start is, in metres east and north of it.
const CAR_M: (f64, f64) = (3.5, 7.0);
/// Higher than this over the driver's own height somebody is on the roof, in metres.
const ON_ROOF_M: f64 = 0.4;
/// How near the car someone stands to climb it, in metres from its middle.
const BESIDE_M: f64 = 1.9;
/// How far someone may be shifted over the roof by a gentle drive, in metres.
const SHIFTED_MOST_M: f64 = 0.35;
/// How far from the car a hard stop throws whoever stood on it at least, in metres.
const THROWN_LEAST_M: f64 = 2.0;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 40.0;

/// What the check of standing on a moving car measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandsReport {
    /// How far the car went with somebody on its roof, in metres.
    pub went_m: f64,
    /// How fast it went at most, in metres per second.
    pub fastest_m_s: f64,
    /// How far that somebody was shifted over the roof, in metres.
    pub shifted_m: f64,
    /// How far they were from the car once it had been stopped hard, in metres.
    pub thrown_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where a player is on the server: metres east, up and north of the start.
fn place(table: &Table, seat: usize) -> Result<(f64, f64, f64), String> {
    let peer = table.seats.get(seat).ok_or("an empty seat")?.peer;
    let eyes = table.server.world().resource::<crate::Eyes>();
    let at = eyes
        .and_then(|eyes| eyes.of(peer))
        .ok_or("a player is nowhere")?;
    let local = table.frame.to_local(at);
    Ok((local.x, local.y, -local.z))
}

pub(super) fn set(table: &Table, seat: usize, change: impl FnOnce(&mut PlayerInput)) {
    if let Some(seat) = table.seats.get(seat) {
        change(&mut lock(&seat.shared).input);
    }
}

/// Walks a player to a place, in metres east and north of the start.
pub(super) fn walk_to(table: &mut Table, seat: usize, to: (f64, f64)) -> Result<(), String> {
    for _ in 0..(WITHIN_S * RATE_HZ) as u32 {
        let (east_m, _, north_m) = place(table, seat)?;
        let (east, north) = (to.0 - east_m, to.1 - north_m);
        if east.hypot(north) < 0.25 {
            set(table, seat, |input| input.forward = 0.0);
            table.run(0.5);
            return Ok(());
        }
        set(table, seat, |input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = 0.4;
        });
        table.step();
    }
    Err(format!(
        "a player did not get to {to:?} from {:?}",
        place(table, seat)
    ))
}

/// Where the one on the roof is from the driver, in metres apart and higher.
fn over(table: &Table) -> Result<(f64, f64), String> {
    let (rider, driver) = (place(table, 0)?, place(table, 1)?);
    Ok((
        (rider.0 - driver.0).hypot(rider.2 - driver.2),
        rider.1 - driver.1,
    ))
}

/// Has the car driven with somebody on its roof for so many seconds. Returns the
/// farthest they were shifted from where they stood, in metres.
fn drive(
    table: &mut Table,
    seconds: f64,
    (forward, right): (f32, f32),
    report: &mut StandsReport,
) -> Result<f64, String> {
    set(table, 1, |input| {
        input.forward = forward;
        input.right = right;
    });
    let stood_m = over(table)?.0;
    let mut shifted_m: f64 = 0.0;
    let mut before = place(table, 1)?;
    for _ in 0..(seconds * RATE_HZ) as u32 {
        table.step();
        let now = place(table, 1)?;
        let step_m = (now.0 - before.0).hypot(now.2 - before.2);
        before = now;
        report.went_m += step_m;
        report.fastest_m_s = report.fastest_m_s.max(step_m * RATE_HZ);
        shifted_m = shifted_m.max((over(table)?.0 - stood_m).abs());
    }
    Ok(shifted_m)
}

/// Has a player ride on the roof of a car on `physics` and reports how it went, or says
/// what went wrong. Without solid cars there is no roof, and nothing is looked at.
pub fn check_stands(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<StandsReport, String> {
    let mut report = StandsReport {
        went_m: 0.0,
        fastest_m_s: 0.0,
        shifted_m: 0.0,
        thrown_m: 0.0,
        frames: 0,
    };
    if !physics().capabilities().collisions {
        return Ok(report);
    }
    let mut table = table(physics(), |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    table.sit();
    table.sit();
    table.until("two players seeing each other", 30.0, |table| {
        table.everyone_sees(1)
    })?;

    // One climbs up from the west side, the other gets in behind them.
    walk_to(&mut table, 0, (CAR_M.0 - BESIDE_M, CAR_M.1))?;
    set(&table, 0, |input| {
        input.heading_rad = std::f32::consts::FRAC_PI_2;
        input.forward = 1.0;
        input.jump = true;
    });
    let ground_m = place(&table, 0)?.1;
    table.until("climbing the car", 3.0, |table| {
        table.seats[0].activity() == Some(PlayerActivity::Climbing)
    })?;
    set(&table, 0, |input| {
        input.forward = 0.0;
        input.jump = false;
    });
    table.until("standing on the car", 5.0, |table| {
        table.seats[0].activity() == Some(PlayerActivity::OnFoot)
            && place(table, 0).is_ok_and(|at| at.1 > ground_m + 1.0)
    })?;
    walk_to(&mut table, 1, (CAR_M.0 - BESIDE_M, CAR_M.1 - 1.0))?;
    set(&table, 1, |input| input.use_presses += 1);
    table.until("the other taking the wheel", 3.0, |table| {
        table.seats[1].activity() == Some(PlayerActivity::Driving)
    })?;
    table.run(1.0);
    expect(over(&table)?.1 > ON_ROOF_M, || {
        format!("nobody is on the roof: {:?}", over(&table))
    })?;

    for (seconds, controls) in [(4.0, (0.5, 0.0)), (2.0, (0.3, 0.25)), (2.0, (0.3, -0.25))] {
        let shifted_m = drive(&mut table, seconds, controls, &mut report)?;
        report.shifted_m = report.shifted_m.max(shifted_m);
    }
    let (_, higher_m) = over(&table)?;
    expect(
        higher_m > ON_ROOF_M && report.shifted_m < SHIFTED_MOST_M,
        || format!("the roof did not carry them: {higher_m:.2} m up after {report:?}"),
    )?;

    // Up in the air they keep their speed, and come down on the roof.
    let mut most_m: f64 = 0.0;
    set(&table, 1, |input| input.right = 0.0);
    set(&table, 0, |input| input.jump = true);
    for frame in 0..(1.5 * RATE_HZ) as u32 {
        table.step();
        if frame == 10 {
            set(&table, 0, |input| input.jump = false);
        }
        most_m = most_m.max(over(&table)?.1);
    }
    let (_, down_m) = over(&table)?;
    expect(most_m > down_m + 0.2 && down_m > ON_ROOF_M, || {
        format!("a jump on the roof went {most_m:.2} m up and ended at {down_m:.2} m")
    })?;

    // Fast, and then into a stop.
    drive(&mut table, 4.0, (1.0, 0.0), &mut report)?;
    let apart_m = over(&table)?.0;
    set(&table, 1, |input| {
        input.forward = -1.0;
        input.jump = true;
    });
    table.run(4.0);
    report.thrown_m = over(&table)?.0 - apart_m;
    report.frames = table.frames;
    expect(report.thrown_m > THROWN_LEAST_M, || {
        format!("nobody was thrown off by a hard stop: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_looked_at_on_the_null_engine() {
        let report = check_stands(|| Box::new(ow_null::NullPhysics::new()));
        assert_eq!(report.map(|report| report.frames), Ok(0));
    }
}
