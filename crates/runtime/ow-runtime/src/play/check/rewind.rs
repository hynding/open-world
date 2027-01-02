//! The headless check that the server judges a push by what the player saw.
//!
//! One player on a town street, 150 ms from the server each way, goes
//! after the people walking there and presses the push control the moment
//! their own screen shows someone within reach. That screen is a quarter
//! of a second behind the server, and the press takes its time to arrive,
//! so by then the person has walked on, often out of reach. The push must
//! land all the same.

use super::together::table_on;
use super::{Coast, HOUSE_HALF_DEPTH_M, RATE_HZ, SHOP_NORTH_M, expect, lock};
use crate::play::server::LawWatch;
use ow_port_physics::PhysicsPort;

/// How long the player pushes people for, in seconds.
const PUSH_SECONDS: f64 = 480.0;
/// How long the street is given to fill first, in seconds.
const SETTLE_SECONDS: f64 = 10.0;
/// How near someone must be on the player's screen for them to press, in
/// metres: just within the reach of a push, which is 1.6 m.
const PRESS_WITHIN_M: f64 = 1.5;
/// How far off the way the player faces on their own screen someone may be for them to press,
/// in radians. A push only reaches forward, and turning round to somebody takes a moment.
const PRESS_AHEAD_RAD: f64 = 0.8;
/// How long a press is given to be answered before another, in seconds.
const ANSWER_S: f64 = 1.5;
/// People this near someone just pushed over are left alone, in metres.
const DOWN_WITHIN_M: f64 = 3.0;
/// How many of those last pushed over are left alone. One who is down, or just getting up, is
/// nearest to the pusher and cannot be pushed again, whatever was seen.
const LEFT_ALONE: usize = 7;
/// The fewest presses the check must have made to say anything.
const PRESSES_LEAST: u32 = 10;
/// The least share of presses that must push someone over.
const LANDED_LEAST: f64 = 0.9;

/// What the check of pushes over a slow link measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RewindReport {
    /// How many times the player pressed with someone within reach on
    /// their screen.
    pub presses: u32,
    /// How many of those pushed someone over.
    pub landed: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Pushes people over a slow link on the adapter `physics` makes and
/// reports how often it worked, or says what went wrong.
pub fn check_rewind(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RewindReport, String> {
    let mut table = table_on(&Coast::with_town()?, physics(), |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 0.0),
            ("law.enabled", 0.0),
            // Nobody runs from a push, so that everyone goes on walking.
            ("conflict.push_seen_within_m", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    table.sit();
    table.until("the player standing on the street", 30.0, |table| {
        table.seats[0].own(&table.frame).is_some()
    })?;
    table.run(SETTLE_SECONDS);
    let pushes = |table: &super::together::Table| {
        table
            .server
            .world()
            .resource::<LawWatch>()
            .map_or(0, |watch| watch.pushes)
    };

    let mut presses = 0;
    let mut wait = 0_u32;
    let mut pushed_at = Vec::new();
    let before = pushes(&table);
    for _ in 0..(PUSH_SECONDS * RATE_HZ) as u32 {
        table.step();
        wait = wait.saturating_sub(1);
        let Some(own) = table.seats[0].own(&table.frame) else {
            continue;
        };
        let nearest = table.seats[0]
            .others(&table.frame)
            .into_iter()
            // Not the keepers behind their counters, whom nobody can push.
            .filter(|(_, north)| *north < SHOP_NORTH_M - HOUSE_HALF_DEPTH_M - 1.0)
            .filter(|at| {
                pushed_at
                    .iter()
                    .all(|down: &(f64, f64)| (at.0 - down.0).hypot(at.1 - down.1) > DOWN_WITHIN_M)
            })
            .map(|at| (at.0 - own.0, at.1 - own.1))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        let mut shared = lock(&table.seats[0].shared);
        let Some((east, north)) = nearest else {
            shared.input.forward = 0.0;
            continue;
        };
        let away_m = east.hypot(north);
        shared.input.heading_rad = east.atan2(north) as f32;
        shared.input.forward = 1.0;
        shared.input.sprint = away_m > 4.0;
        let off_rad = ow_math::wrap_angle(east.atan2(north) - shared.facing_rad);
        if away_m < PRESS_WITHIN_M && off_rad.abs() < PRESS_AHEAD_RAD && wait == 0 {
            shared.input.push_presses += 1;
            presses += 1;
            wait = (ANSWER_S * RATE_HZ) as u32;
            pushed_at.push((own.0 + east, own.1 + north));
            if pushed_at.len() > LEFT_ALONE {
                pushed_at.remove(0);
            }
        }
    }
    table.run(ANSWER_S);
    let landed = pushes(&table) - before;
    expect(presses >= PRESSES_LEAST, || {
        format!("the player came within reach of only {presses} people")
    })?;
    expect(
        f64::from(landed) >= LANDED_LEAST * f64::from(presses),
        || format!("only {landed} of {presses} pushes at someone within reach landed"),
    )?;
    Ok(RewindReport {
        presses,
        landed,
        frames: table.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_push_lands_on_whoever_the_player_saw_within_reach() {
        let report = check_rewind(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.landed >= PRESSES_LEAST, "{report:?}");
    }
}
