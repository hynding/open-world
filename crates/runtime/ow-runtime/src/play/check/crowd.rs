//! The headless check of a hundred players in one place.
//!
//! One server and a hundred clients on the same slow in-process network
//! as the eight of [`check_together`](super::check_together): 150 ms
//! each way, one unreliable message in fifty lost. Everyone joins,
//! stands in rows, and walks out in a fan. The check is of what a
//! crowd costs and what it does to what each player is shown: nobody
//! is left out, each client's share of the link stays inside its
//! budget, and the people nearest a player are still shown close to
//! where they are.

use super::together::{DELAY_SECONDS, Table, table};
use super::{expect, lock};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How many players the crowd has.
pub const CROWD: usize = 100;
/// How long the crowd walks for, in seconds.
const WALK_SECONDS: f64 = 12.0;
/// How many of the people nearest a player are measured.
const NEAREST: usize = 8;
/// The most a client may be sent while the crowd walks, in bytes a
/// second: the shipped budget for one client (`net.budget_bytes_s`,
/// 64 kB) with room for the messages that are not part of it (the
/// player's status, who is here).
const BYTES_PER_SECOND_MOST: f64 = 72_000.0;
/// The furthest one of the people nearest a player may be shown from
/// where that person's own screen has them, in metres: the delay both
/// ways and the smoothing, at a run.
const NEAREST_APART_MOST_M: f64 = 2.5;

/// What the crowd check measured.
#[derive(Debug, Clone, PartialEq)]
pub struct CrowdReport {
    /// How many players were in the session.
    pub players: usize,
    /// How long it took for everyone to be welcomed and on foot, in
    /// seconds of the session.
    pub joined_after_s: f64,
    /// The fewest other players any client was shown at the end of the
    /// walk, with everyone moving.
    pub fewest_shown: usize,
    /// What reached a client while everyone walked, in bytes per second:
    /// the average over the clients, and the most any one was sent.
    pub bytes_per_second: (f64, f64),
    /// The furthest any of the eight people nearest a player was shown
    /// from where that person's own screen had them, at the end of the
    /// walk, in metres.
    pub nearest_apart_m: f64,
    /// How far the player who walked least went, in metres.
    pub walked_m: f64,
    /// How many times the server advanced the world.
    pub ticks: u32,
    /// How long one tick of the server took while the crowd walked, by
    /// the host's clock: the mean and the longest, in seconds. `None`
    /// when the check was given no clock.
    pub server_tick_s: Option<(f64, f64)>,
}

/// How far each of the people nearest the player in one seat is shown
/// from where their own screen has them, at worst, in metres.
fn nearest_apart_m(table: &Table, seat: usize) -> Option<f64> {
    let own = table.seats.get(seat)?.own(&table.frame)?;
    let mut truths: Vec<(f64, (f64, f64))> = table
        .seats
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != seat)
        .filter_map(|(_, other)| other.own(&table.frame))
        .map(|at| ((at.0 - own.0).hypot(at.1 - own.1), at))
        .collect();
    truths.sort_by(|a, b| a.0.total_cmp(&b.0));
    let shown = table.seats.get(seat)?.others(&table.frame);
    Some(
        truths
            .iter()
            .take(NEAREST)
            .map(|(_, truth)| {
                shown
                    .iter()
                    .map(|at| (at.0 - truth.0).hypot(at.1 - truth.1))
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0, f64::max),
    )
}

/// Runs the crowd check on the given physics adapter.
pub fn check_crowd(physics: impl FnOnce() -> Box<dyn PhysicsPort>) -> Result<CrowdReport, String> {
    crowd(physics(), None)
}

/// Runs the crowd check and times the server's ticks while the crowd
/// walks, by a clock the host gives: a function that returns seconds
/// that only go up. The check has no clock of its own.
pub fn check_crowd_timed(
    physics: impl FnOnce() -> Box<dyn PhysicsPort>,
    clock: Box<dyn FnMut() -> f64>,
) -> Result<CrowdReport, String> {
    crowd(physics(), Some(clock))
}

fn crowd(
    physics: Box<dyn PhysicsPort>,
    clock: Option<Box<dyn FnMut() -> f64>>,
) -> Result<CrowdReport, String> {
    let mut table = table(physics, |config| {
        let _ = config.rules.set("session.max_players", CROWD as f64);
    })?;
    table.clock = clock;
    for _ in 0..CROWD {
        table.sit();
    }
    let joined_after_s = table.until("a hundred players joining", 60.0, |table| {
        table
            .seats
            .iter()
            .all(|seat| seat.activity() == Some(PlayerActivity::OnFoot))
    })?;
    // Long enough for every client to have been sent everyone in reach.
    table.run(8.0);
    let began: Vec<Option<(f64, f64)>> = table
        .seats
        .iter()
        .map(|seat| seat.own(&table.frame))
        .collect();

    let carried_before: Vec<u64> = table
        .seats
        .iter()
        .map(|seat| table.hub.carried_bytes(seat.peer))
        .collect();
    for (index, seat) in table.seats.iter().enumerate() {
        let mut shared = lock(&seat.shared);
        // A fan from north-west through north to north-east.
        shared.input.heading_rad = (index as f32 / (CROWD - 1) as f32 - 0.5) * 2.4;
        shared.input.forward = 1.0;
    }
    table.ticked = (0.0, 0.0, 0);
    table.run(WALK_SECONDS);
    let server_tick_s = (table.clock.is_some() && table.ticked.2 > 0)
        .then(|| (table.ticked.0 / f64::from(table.ticked.2), table.ticked.1));
    let sent: Vec<f64> = table
        .seats
        .iter()
        .zip(&carried_before)
        .map(|(seat, before)| (table.hub.carried_bytes(seat.peer) - before) as f64 / WALK_SECONDS)
        .collect();
    let bytes_per_second = (
        sent.iter().sum::<f64>() / CROWD as f64,
        sent.iter().copied().fold(0.0, f64::max),
    );
    // Counted while everyone is moving, when the link is fullest.
    let fewest_shown = table
        .seats
        .iter()
        .map(|seat| lock(&seat.shared).people.len())
        .min()
        .unwrap_or(0);
    let mut nearest_apart: f64 = 0.0;
    for seat in 0..table.seats.len() {
        nearest_apart = nearest_apart
            .max(nearest_apart_m(&table, seat).ok_or("someone lost sight of themselves")?);
    }
    let walked_m = table
        .seats
        .iter()
        .zip(&began)
        .filter_map(|(seat, from)| {
            let (at, from) = (seat.own(&table.frame)?, (*from)?);
            Some((at.0 - from.0).hypot(at.1 - from.1))
        })
        .fold(f64::INFINITY, f64::min);

    expect(fewest_shown == CROWD - 1, || {
        format!(
            "a client was shown only {fewest_shown} of the other {}",
            CROWD - 1
        )
    })?;
    expect(bytes_per_second.1 < BYTES_PER_SECOND_MOST, || {
        format!(
            "a client was sent {:.0} bytes a second in the crowd",
            bytes_per_second.1
        )
    })?;
    expect(nearest_apart < NEAREST_APART_MOST_M, || {
        format!(
            "one of the people nearest a player was shown {nearest_apart:.2} m from where they were, \
             {DELAY_SECONDS} s away"
        )
    })?;
    expect(walked_m.is_finite() && walked_m > 5.0, || {
        format!("someone in the crowd walked only {walked_m:.1} m")
    })?;
    Ok(CrowdReport {
        players: table.seats.len(),
        joined_after_s,
        fewest_shown,
        bytes_per_second,
        nearest_apart_m: nearest_apart,
        walked_m,
        ticks: table.frames,
        server_tick_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hundred_players_share_a_place_within_each_clients_budget() {
        let report = check_crowd(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert_eq!(report.players, CROWD, "{report:?}");
    }
}
