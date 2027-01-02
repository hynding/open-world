//! The headless check that a driver on a slow link is led too.
//!
//! One player, 150 ms from the server each way, gets into the car by the
//! start, pulls away, steers, brakes and backs up. What they press now
//! reaches the server in 150 ms, so the car on their screen should be
//! where the server will have it then. The check holds the one against
//! the other all the way.

use super::together::{DELAY_SECONDS, Table, table};
use super::{RATE_HZ, expect, lock};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the car stands, in metres east and north of the start.
const CAR_AT_M: (f64, f64) = (3.5, 7.0);
/// How near the car the player walks before getting in, in metres.
const NEAR_CAR_M: f64 = 2.0;
/// The drive: how long, in seconds, and the pedals and the wheel.
const DRIVE: [(f64, f32, f32); 7] = [
    (4.0, 1.0, 0.0),
    (1.5, 1.0, 0.35),
    (1.5, 0.6, -0.35),
    (1.5, 0.0, 0.0),
    (2.5, -1.0, 0.0),
    (2.0, -1.0, 0.3),
    (1.5, 0.0, 0.0),
];
/// How fast the car must go north to have answered the pedal, in metres
/// per second. It stands on a slope and may be rolling back a little.
const ANSWER_SEEN_M_S: f64 = 0.4;
/// The farthest the car may be drawn from where the server has it when
/// the controls arrive, in metres.
const OUT_MOST_M: f64 = 1.0;
/// How much sooner, at least, the car must move on the driver's screen
/// than on the server, in seconds: most of the way there, which is as
/// good as no network at all.
const SOONER_LEAST_S: f64 = DELAY_SECONDS - 0.05;
/// The most the drawn car's speed may change from one frame to the next,
/// in metres per second: a jump shows as more.
const JERK_MOST_M_S: f64 = 4.0;

/// What the check of a driver's lead measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriveLeadReport {
    /// How long the pedal took to show on the driver's own screen, in
    /// seconds. Some of it is the engine's own pull.
    pub answered_after_s: f64,
    /// How long it took the server's own car to do the same, in seconds.
    pub went_after_s: f64,
    /// How far the car was ever drawn from where the server had it when
    /// the controls of that moment arrived, in metres.
    pub out_most_m: f64,
    /// The same, on average.
    pub out_mean_m: f64,
    /// The most the drawn car's speed changed from one frame to the
    /// next, in metres per second.
    pub jerk_most_m_s: f64,
    /// The fastest the car went, in metres per second.
    pub top_speed_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where the car is, on the driver's screen and on the server, in metres
/// east, up and south of the start.
fn both(table: &Table) -> Option<(DVec3, DVec3)> {
    let own = lock(&table.seats[0].shared).followed?.to_ecef();
    let eyes = table.server.world().resource::<crate::Eyes>()?;
    let real = eyes.of(table.seats[0].peer)?;
    let flat = |place: DVec3| {
        let local = table.frame.to_local(place);
        DVec3::new(local.x, 0.0, local.z)
    };
    Some((flat(own), flat(real)))
}

/// Drives over a slow link on the adapter `physics` makes and reports how
/// it looked to the driver, or says what went wrong.
pub fn check_drive_lead(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<DriveLeadReport, String> {
    // The hills the car ends on are bare: the lead is judged on open ground,
    // and a wild tree stops the server's car alone.
    let mut table = table(physics(), |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    table.sit();
    table.until("the player standing by the car", 30.0, |table| {
        table.seats[0].activity() == Some(PlayerActivity::OnFoot)
            && table.seats[0].own(&table.frame).is_some()
    })?;
    table.run(1.0);
    for _ in 0..(20.0 * RATE_HZ) as u32 {
        let at = table.seats[0].own(&table.frame).unwrap_or_default();
        let (east, north) = (CAR_AT_M.0 - at.0, CAR_AT_M.1 - at.1);
        if east.hypot(north) < NEAR_CAR_M {
            break;
        }
        {
            let mut shared = lock(&table.seats[0].shared);
            shared.input.heading_rad = east.atan2(north) as f32;
            shared.input.forward = 1.0;
        }
        table.step();
    }
    lock(&table.seats[0].shared).input.forward = 0.0;
    table.run(1.0);
    {
        let mut shared = lock(&table.seats[0].shared);
        shared.input.heading_rad = 0.0;
        shared.input.use_presses += 1;
    }
    table.until("getting into the car", 2.0, |table| {
        table.seats[0].activity() == Some(PlayerActivity::Driving)
    })?;
    table.run(2.0);

    let lost = || "the driver lost sight of the car".to_owned();
    let mut seen = Vec::new();
    for (seconds, pedals, wheel) in DRIVE {
        {
            let mut shared = lock(&table.seats[0].shared);
            shared.input.forward = pedals;
            shared.input.right = wheel;
        }
        for _ in 0..(seconds * RATE_HZ) as u32 {
            table.step();
            let now = both(&table).ok_or_else(lost)?;
            seen.push(now);
        }
    }
    let off_after_s = |place: &dyn Fn(&(DVec3, DVec3)) -> DVec3| {
        seen.windows(2)
            .position(|pair| (place(&pair[0]).z - place(&pair[1]).z) * RATE_HZ > ANSWER_SEEN_M_S)
            .map(|frame| (frame + 2) as f64 / RATE_HZ)
            .ok_or("the car never moved off".to_owned())
    };
    let answered_after_s = off_after_s(&|both| both.0)?;
    let went_after_s = off_after_s(&|both| both.1)?;
    let later = (DELAY_SECONDS * RATE_HZ).round() as usize;
    let out: Vec<f64> = seen
        .iter()
        .zip(seen.iter().skip(later))
        .map(|(now, then)| now.0.distance(then.1))
        .collect();
    let speeds: Vec<DVec3> = seen
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].0) * RATE_HZ)
        .collect();
    let report = DriveLeadReport {
        answered_after_s,
        went_after_s,
        out_most_m: out.iter().copied().fold(0.0, f64::max),
        out_mean_m: out.iter().sum::<f64>() / out.len().max(1) as f64,
        jerk_most_m_s: speeds
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .fold(0.0, f64::max),
        top_speed_m_s: speeds
            .iter()
            .map(|speed| speed.length())
            .fold(0.0, f64::max),
        frames: table.frames,
    };
    expect(report.top_speed_m_s > 8.0, || {
        format!("the car hardly went: {report:?}")
    })?;
    expect(went_after_s - answered_after_s > SOONER_LEAST_S, || {
        format!("the pedal took too long to show: {report:?}")
    })?;
    expect(report.out_most_m < OUT_MOST_M, || {
        format!("the car was drawn far from where it was going to be: {report:?}")
    })?;
    expect(report.jerk_most_m_s < JERK_MOST_M_S, || {
        format!("the car jumped on the driver's own screen: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_driver_sees_their_own_steering_at_once() {
        let report = check_drive_lead(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.out_mean_m < 0.5, "{report:?}");
    }
}
