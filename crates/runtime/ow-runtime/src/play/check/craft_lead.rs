//! The headless check that a player on a slow link is led in whatever they
//! move in: the jetpack, the motorcycle, the boat and the aeroplane, and
//! the fall, the wingsuit and the parachute.
//!
//! What they press now reaches the server in 150 ms, so what is on their
//! screen should be where the server will have it then. The check holds
//! the one against the other through a few seconds of steering in each.

use super::together::{DELAY_SECONDS, Table, table};
use super::{RATE_HZ, expect, lock};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, PlayerInput};

/// Where the motorcycle, the aeroplane and the boat are left, in metres
/// east and north of the start.
const BIKE_AT_M: (f64, f64) = (-5.5, 2.0);
const PLANE_AT_M: (f64, f64) = (30.0, 0.0);
const BOAT_AT_M: (f64, f64) = (0.0, -78.0);
/// How near one of them the player walks before getting in, in metres.
const NEAR_M: f64 = 2.5;
/// How high the player who falls starts, in metres.
const ALOFT_M: f64 = 1_200.0;
/// The farthest anything may be drawn from where the server has it when
/// the controls arrive, in metres.
const OUT_MOST_M: f64 = 2.0;
/// The most the drawn speed may change from one frame to the next, in
/// metres per second: a jump shows as more.
const JERK_MOST_M_S: f64 = 8.0;

/// How one of the things a player moves in looked from its controls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LedLeg {
    /// What the player was doing.
    pub activity: PlayerActivity,
    /// How far it was ever drawn from where the server had it when the
    /// controls of that moment arrived, in metres.
    pub out_most_m: f64,
    /// The same, on average.
    pub out_mean_m: f64,
    /// How far it would have been, on average, drawn where the server
    /// last had it, in metres.
    pub unled_mean_m: f64,
    /// The most the drawn speed changed from one frame to the next, in
    /// metres per second.
    pub jerk_most_m_s: f64,
}

/// What the check of the lead in everything but a car measured.
#[derive(Debug, Clone, PartialEq)]
pub struct CraftLeadReport {
    /// Each thing in turn.
    pub legs: Vec<LedLeg>,
    /// How many frames both sessions took.
    pub frames: u32,
}

/// Part of a leg: how long, in seconds, and what is held down.
type Part = (f64, fn(&mut PlayerInput));

/// Where the player is, on their own screen and on the server, in metres
/// east, up and south of the start.
fn both(table: &Table) -> Option<(DVec3, DVec3)> {
    let own = lock(&table.seats[0].shared).followed?.to_ecef();
    let eyes = table.server.world().resource::<crate::Eyes>()?;
    let real = eyes.of(table.seats[0].peer)?;
    Some((table.frame.to_local(own), table.frame.to_local(real)))
}

pub(super) fn hold(table: &mut Table, change: impl FnOnce(&mut PlayerInput)) {
    change(&mut lock(&table.seats[0].shared).input);
}

pub(super) fn let_go(input: &mut PlayerInput) {
    (input.forward, input.right) = (0.0, 0.0);
    (input.jump, input.crouch, input.sprint) = (false, false, false);
}

pub(super) fn becomes(table: &mut Table, activity: PlayerActivity) -> Result<(), String> {
    table
        .until(&format!("{activity:?}"), 5.0, |table| {
            table.seats[0].activity() == Some(activity)
        })
        .map(|_| ())
}

pub(super) fn walk(table: &mut Table, to_m: (f64, f64)) {
    walk_within(table, to_m, NEAR_M);
}

/// Walks or swims to within `near_m` metres of a place, given in metres
/// east and north of the start.
pub(super) fn walk_within(table: &mut Table, to_m: (f64, f64), near_m: f64) {
    for _ in 0..(120.0 * RATE_HZ) as u32 {
        let at = table.seats[0].own(&table.frame).unwrap_or_default();
        let (east, north) = (to_m.0 - at.0, to_m.1 - at.1);
        if east.hypot(north) < near_m {
            break;
        }
        hold(table, |input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = 1.0;
        });
        table.step();
    }
    hold(table, let_go);
    table.run(1.0);
}

/// Steers through `parts` and measures how it looked.
pub(super) fn steer(
    table: &mut Table,
    activity: PlayerActivity,
    parts: &[Part],
) -> Result<LedLeg, String> {
    let mut seen = Vec::new();
    for (seconds, press) in parts {
        hold(table, |input| {
            let_go(input);
            press(input);
        });
        for _ in 0..(seconds * RATE_HZ) as u32 {
            table.step();
            let now = both(table).ok_or("the player lost sight of themselves".to_owned())?;
            seen.push(now);
        }
        let doing = table.seats[0].activity();
        expect(doing == Some(activity), || {
            format!("{activity:?} ended early, with {doing:?}")
        })?;
    }
    let later = (DELAY_SECONDS * RATE_HZ).round() as usize;
    let out: Vec<f64> = seen
        .iter()
        .zip(seen.iter().skip(later))
        .map(|(now, then)| now.0.distance(then.1))
        .collect();
    // Without a lead the newest word is as old as the way back is long.
    let unled = seen
        .iter()
        .zip(seen.iter().skip(2 * later))
        .map(|(now, then)| now.1.distance(then.1))
        .sum::<f64>();
    let speeds: Vec<DVec3> = seen
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].0) * RATE_HZ)
        .collect();
    let leg = LedLeg {
        activity,
        out_most_m: out.iter().copied().fold(0.0, f64::max),
        out_mean_m: out.iter().sum::<f64>() / out.len().max(1) as f64,
        unled_mean_m: unled / seen.len().saturating_sub(2 * later).max(1) as f64,
        jerk_most_m_s: speeds
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .fold(0.0, f64::max),
    };
    expect(leg.out_most_m < OUT_MOST_M, || {
        format!("drawn far from where it was going to be: {leg:?}")
    })?;
    expect(leg.out_mean_m < leg.unled_mean_m * 0.5, || {
        format!("the lead did not help much: {leg:?}")
    })?;
    expect(leg.jerk_most_m_s < JERK_MOST_M_S, || {
        format!("it jumped on the player's own screen: {leg:?}")
    })?;
    Ok(leg)
}

pub(super) fn seated(mut table: Table) -> Result<Table, String> {
    table.sit();
    table.until("the player arriving", 30.0, |table| {
        table.seats[0]
            .activity()
            .is_some_and(|activity| activity != PlayerActivity::Waiting)
            && table.seats[0].own(&table.frame).is_some()
    })?;
    table.run(1.0);
    Ok(table)
}

/// Rides, sails, flies and falls over a slow link on the adapter `physics`
/// makes and reports how it looked to the player, or says what went wrong.
pub fn check_craft_lead(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CraftLeadReport, String> {
    use PlayerActivity::{Boating, Flying, Freefall, Jetpack, OnFoot, Parachute, Riding, Wingsuit};
    let mut legs = Vec::new();
    let mut table = seated(self::table(physics(), |_| {})?)?;

    hold(&mut table, |input| input.gear_presses += 1);
    becomes(&mut table, Jetpack)?;
    legs.push(steer(
        &mut table,
        Jetpack,
        &[
            (2.0, |input| input.jump = true),
            (2.0, |input| input.forward = 1.0),
            (1.5, |input| input.right = 1.0),
            (3.0, |input| input.crouch = true),
        ],
    )?);
    hold(&mut table, let_go);
    table.run(1.0);
    hold(&mut table, |input| input.gear_presses += 1);
    becomes(&mut table, OnFoot)?;

    walk(&mut table, BIKE_AT_M);
    hold(&mut table, |input| input.use_presses += 1);
    becomes(&mut table, Riding)?;
    table.run(1.0);
    legs.push(steer(
        &mut table,
        Riding,
        &[
            (3.0, |input| input.forward = 1.0),
            (1.5, |input| (input.forward, input.right) = (0.5, 0.6)),
            (1.5, |input| input.right = -0.6),
            (3.0, |input| input.forward = -1.0),
        ],
    )?);
    hold(&mut table, |input| {
        let_go(input);
        input.use_presses += 1;
    });
    becomes(&mut table, OnFoot)?;

    walk(&mut table, PLANE_AT_M);
    hold(&mut table, |input| input.use_presses += 1);
    becomes(&mut table, Flying)?;
    table.run(1.0);
    legs.push(steer(
        &mut table,
        Flying,
        &[
            (22.0, |input| (input.forward, input.jump) = (1.0, true)),
            (3.0, |input| (input.jump, input.right) = (true, 1.0)),
            (3.0, |input| (input.jump, input.right) = (true, -1.0)),
            (2.0, |_| {}),
        ],
    )?);
    let mut frames = table.frames;

    let mut table = seated(self::table(physics(), |_| {})?)?;
    walk(&mut table, BOAT_AT_M);
    hold(&mut table, |input| input.use_presses += 1);
    becomes(&mut table, Boating)?;
    table.run(1.0);
    legs.push(steer(
        &mut table,
        Boating,
        &[
            (5.0, |input| input.forward = 1.0),
            (3.0, |input| (input.forward, input.right) = (1.0, 1.0)),
            (3.0, |input| (input.forward, input.right) = (1.0, -1.0)),
            (3.0, |input| input.forward = -1.0),
        ],
    )?);
    frames += table.frames;

    let mut table = seated(self::table(physics(), |config| {
        config.aloft_m = Some(ALOFT_M);
    })?)?;
    becomes(&mut table, Freefall)?;
    legs.push(steer(
        &mut table,
        Freefall,
        &[
            (2.0, |input| input.forward = 1.0),
            (2.0, |input| input.right = 1.0),
        ],
    )?);
    hold(&mut table, |input| input.gear_presses += 1);
    becomes(&mut table, Wingsuit)?;
    table.run(1.0);
    legs.push(steer(
        &mut table,
        Wingsuit,
        &[
            (3.0, |_| {}),
            (2.0, |input| input.right = 1.0),
            (2.0, |input| (input.forward, input.right) = (-0.5, -1.0)),
        ],
    )?);
    hold(&mut table, |input| {
        let_go(input);
        input.gear_presses += 1;
    });
    becomes(&mut table, Parachute)?;
    table.run(1.0);
    legs.push(steer(
        &mut table,
        Parachute,
        &[
            (3.0, |input| input.right = 1.0),
            (2.0, |input| input.right = -1.0),
            (2.0, |input| input.jump = true),
        ],
    )?);
    frames += table.frames;
    Ok(CraftLeadReport { legs, frames })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn whatever_a_player_moves_in_answers_at_once() {
        let report = check_craft_lead(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.legs.len(), 7);
        for leg in &report.legs {
            assert!(leg.out_mean_m < 1.0, "{leg:?}");
        }
    }
}
