//! The headless check that a player on a slow link is led under water, on
//! a wave and on a grappling line.
//!
//! Diving and swinging are held against where the server has the player
//! once the controls arrive, as everything else a player moves in is. A
//! surfer is carried by the wave whatever they press, and stays on the
//! wave as it is shown; what is led is the trimming, so there the check
//! times how soon a pressed key shows along the wave.

use super::craft_lead::{LedLeg, becomes, hold, let_go, seated, steer, walk, walk_within};
use super::together::{DELAY_SECONDS, Table, table};
use super::{RATE_HZ, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the player dives and paddles for a wave, in metres east and north
/// of the start: the made-up sea is about 4.5 m deep there.
const OUT_AT_M: (f64, f64) = (24.0, -92.0);
/// The deepest water a breaker can be caught in for this check, in
/// metres: deeper than as shipped, because the made-up beach is steep.
const CATCH_DEPTH_M: f64 = 5.5;
/// How long a diver may take to float up, in seconds.
const COMING_UP_S: f64 = 20.0;
/// How long the player waits for a wave, in seconds.
const WAVE_WAIT_S: f64 = 20.0;
/// How far along the wave the first trim must carry a surfer to count as
/// seen, in metres.
const TRIM_SEEN_M: f64 = 0.05;
/// The way to the wall of the house that is hooked, in metres east and
/// north of the start.
const TO_WALL_M: [(f64, f64); 3] = [(-15.0, 12.0), (-34.0, 15.0), (-34.0, 19.5)];
/// The compass direction the player looks to hook it, in radians: nearly
/// along the wall, so that the swing goes past it and not into it. The
/// client cannot feel walls, and would lead a swinger on into one.
const LOOK_ALONG_RAD: f32 = 1.1;
/// How near each of those the player walks, in metres.
const BY_WALL_M: f64 = 0.8;
/// How far up the player looks to hook it, in radians.
const LOOK_UP_RAD: f32 = 1.15;

/// What the check of the lead of a player's own body measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyLeadReport {
    /// Going down, along and up under water.
    pub dive: LedLeg,
    /// How long after the key a surfer's trim showed on their own screen,
    /// in seconds.
    pub trim_shows_s: f64,
    /// Reeling in and out on the line; `None` where the physics adapter
    /// has no walls to hook.
    pub swing: Option<LedLeg>,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Times how long after a key a surfer's own screen shows them going along
/// the wave.
fn trim(table: &mut Table) -> Result<f64, String> {
    let east = |table: &Table| {
        table.seats[0]
            .own(&table.frame)
            .map(|at| at.0)
            .ok_or("the surfer lost sight of themselves".to_owned())
    };
    let from = east(table)?;
    hold(table, |input| (input.forward, input.right) = (0.0, 1.0));
    for frame in 1..=RATE_HZ as u32 {
        table.step();
        if east(table)? - from > TRIM_SEEN_M {
            return Ok(f64::from(frame) / RATE_HZ);
        }
    }
    Err("the surfer's trim never showed".to_owned())
}

/// Dives, surfs and swings over a slow link on the adapter `physics` makes
/// and reports how it looked to the player, or says what went wrong.
pub fn check_body_lead(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<BodyLeadReport, String> {
    use PlayerActivity::{Diving, Surfing, Swimming, Swinging};
    let walls = physics().capabilities().shape_casts;
    let mut table = seated(self::table(physics(), |config| {
        // The made-up beach faces south.
        let _ = config.rules.set("surf.toward_deg", 0.0);
        let _ = config.rules.set("surf.catch_depth_m", CATCH_DEPTH_M);
    })?)?;
    if walls {
        // Hooked first, while the player is dry and near the house.
        for to_m in TO_WALL_M {
            walk_within(&mut table, to_m, BY_WALL_M);
        }
    }
    let swing = if walls {
        hold(&mut table, |input| {
            input.heading_rad = LOOK_ALONG_RAD;
            input.pitch_rad = LOOK_UP_RAD;
        });
        table.run(0.5);
        // Reeling in from the start: a line that lifts nobody off their
        // feet is let go again.
        hold(&mut table, |input| {
            input.grapple_presses += 1;
            input.jump = true;
        });
        becomes(&mut table, Swinging)?;
        // What was drawn before settles onto the swing first.
        table.run(0.3);
        let leg = steer(
            &mut table,
            Swinging,
            &[
                (0.3, |input| input.jump = true),
                (0.6, |_| {}),
                (0.07, |input| input.crouch = true),
                (0.4, |_| {}),
            ],
        )?;
        hold(&mut table, |input| {
            let_go(input);
            input.grapple_presses += 1;
            input.pitch_rad = 0.0;
        });
        table.run(2.0);
        walk(&mut table, TO_WALL_M[0]);
        Some(leg)
    } else {
        None
    };

    walk(&mut table, OUT_AT_M);
    hold(&mut table, |input| input.crouch = true);
    becomes(&mut table, Diving)?;
    let dive = steer(
        &mut table,
        Diving,
        &[
            (1.0, |input| input.crouch = true),
            (1.0, |input| (input.forward, input.crouch) = (1.0, true)),
            (1.0, |input| input.forward = 1.0),
            (0.5, |input| input.jump = true),
        ],
    )?;
    hold(&mut table, let_go);
    // Afloat again before paddling: nobody catches a wave under water.
    table.until("coming up", COMING_UP_S, |table| {
        table.seats[0].activity() == Some(Swimming)
    })?;

    walk(&mut table, OUT_AT_M);
    hold(&mut table, |input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    table.until("a wave to catch", WAVE_WAIT_S, |table| {
        table.seats[0].activity() == Some(Surfing)
    })?;
    table.run(0.3);
    let trim_shows_s = trim(&mut table)?;
    let report = BodyLeadReport {
        dive,
        trim_shows_s,
        swing,
        frames: table.frames,
    };
    expect(trim_shows_s < DELAY_SECONDS + 0.05, || {
        format!("a surfer's trim took too long to show: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_diver_and_a_surfer_see_their_own_moves_at_once() {
        let report = check_body_lead(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.dive.out_most_m < 0.5, "{report:?}");
        assert!(report.swing.is_none());
    }
}
