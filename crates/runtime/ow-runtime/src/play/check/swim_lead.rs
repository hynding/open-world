//! The headless check that a swimmer on a slow link is led too.
//!
//! One player, 150 ms from the server each way, walks down the beach and
//! into the sea, treads water, and then swims along the shore. The first
//! stroke must show on their own screen before the server can have
//! answered it, and nothing on the way may jump.

use super::together::{DELAY_SECONDS, OWN_AHEAD_MOST_M, STEP_MOST_M, Table, table};
use super::{RATE_HZ, expect, lock};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long the player swims along the shore, in seconds.
const SWIM_SECONDS: f64 = 8.0;
/// How far the first stroke must carry the player to count as seen, in
/// metres. Small, because a swimmer gathers speed slowly: the first five
/// centimetres take a quarter of a second with no network at all.
const STROKE_SEEN_M: f64 = 0.01;
/// How far the player must get in that time, in metres.
const SWUM_LEAST_M: f64 = 5.0;

/// What the check of a swimmer's lead measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwimLeadReport {
    /// How long the first stroke took to show on the swimmer's own
    /// screen, in seconds.
    pub answered_after_s: f64,
    /// How far the swimmer's own screen ever had them from where the
    /// server had them, in metres.
    pub own_from_server_m: f64,
    /// The farthest the swimmer's own figure moved between two frames,
    /// from the beach on, in metres.
    pub largest_step_m: f64,
    /// How far the player swam, in metres.
    pub swum_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// The largest move and the largest gap to the server seen so far, both
/// in metres.
#[derive(Default)]
struct Watch {
    was: Option<(f64, f64)>,
    step_m: f64,
    gap_m: f64,
}

impl Watch {
    fn look(&mut self, table: &Table) {
        let now = table.seats[0].own(&table.frame);
        if let (Some(at), Some(was)) = (now, self.was) {
            self.step_m = self.step_m.max((at.0 - was.0).hypot(at.1 - was.1));
        }
        self.was = now;
        self.gap_m = self.gap_m.max(table.own_from_server_m());
    }
}

/// Swims over a slow link on the adapter `physics` makes and reports how
/// it looked to the swimmer, or says what went wrong.
pub fn check_swim_lead(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<SwimLeadReport, String> {
    let mut table = table(physics(), |_| {})?;
    table.sit();
    table.until("the player standing on the beach", 30.0, |table| {
        table.seats[0].activity() == Some(PlayerActivity::OnFoot)
            && table.seats[0].own(&table.frame).is_some()
    })?;
    table.run(1.0);

    // Down the beach and into the sea.
    let mut watch = Watch::default();
    {
        let mut shared = lock(&table.seats[0].shared);
        shared.input.heading_rad = std::f32::consts::PI;
        shared.input.forward = 1.0;
    }
    let mut afloat = false;
    for _ in 0..(90.0 * RATE_HZ) as u32 {
        table.step();
        watch.look(&table);
        afloat = table.seats[0].activity() == Some(PlayerActivity::Swimming);
        if afloat {
            break;
        }
    }
    expect(afloat, || "the player never got to swim".to_owned())?;
    for _ in 0..(4.0 * RATE_HZ) as u32 {
        table.step();
        watch.look(&table);
    }

    // Treading water, then off along the shore.
    lock(&table.seats[0].shared).input.forward = 0.0;
    table.run(3.0);
    let Some(from) = table.seats[0].own(&table.frame) else {
        return Err("the swimmer lost sight of themselves".to_owned());
    };
    watch.was = Some(from);
    {
        let mut shared = lock(&table.seats[0].shared);
        shared.input.heading_rad = std::f32::consts::FRAC_PI_2;
        shared.input.forward = 1.0;
    }
    let gone = |table: &Table| {
        table.seats[0]
            .own(&table.frame)
            .map_or(0.0, |at| (at.0 - from.0).hypot(at.1 - from.1))
    };
    let mut answered_after_s = None;
    for frame in 1..=(SWIM_SECONDS * RATE_HZ) as u32 {
        table.step();
        watch.look(&table);
        if answered_after_s.is_none() && gone(&table) > STROKE_SEEN_M {
            answered_after_s = Some(f64::from(frame) / RATE_HZ);
        }
    }
    let swum_m = gone(&table);
    let answered_after_s =
        answered_after_s.ok_or("the swimmer never saw themselves move".to_owned())?;
    let report = SwimLeadReport {
        answered_after_s,
        own_from_server_m: watch.gap_m,
        largest_step_m: watch.step_m,
        swum_m,
        frames: table.frames,
    };
    expect(answered_after_s < DELAY_SECONDS + 0.05, || {
        format!("a stroke took too long to show: {report:?}")
    })?;
    expect(swum_m > SWUM_LEAST_M, || {
        format!("the player hardly swam: {report:?}")
    })?;
    expect(watch.gap_m < OWN_AHEAD_MOST_M, || {
        format!("the swimmer was shown far from where the server had them: {report:?}")
    })?;
    expect(watch.step_m < STEP_MOST_M, || {
        format!("the swimmer's own figure jumped: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_swimmer_sees_their_own_stroke_at_once() {
        let report = check_swim_lead(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.swum_m > 0.0, "{report:?}");
    }
}
