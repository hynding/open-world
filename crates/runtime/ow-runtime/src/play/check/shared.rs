//! The headless check of one street shared by two servers.
//!
//! The edge between two servers runs across a street with cars and
//! people on it, and each server has a player within sight of it. Each
//! server puts out the cars and the people that start on its own side
//! and shows them to the other, so both players must see one street: a
//! car or a person near the edge in the one server's world must be in
//! the other's too, in the same place, and cars must drive over the edge
//! without turning into others.

use super::handover::{EDGE_EAST_M, Pair, pair_on};
use super::{Coast, RATE_HZ, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, StandIn};

/// How long the street is given to fill before it is compared, in
/// seconds.
const SETTLE_SECONDS: f64 = 20.0;
/// How long the two servers' streets are compared for, in seconds.
const COMPARE_SECONDS: f64 = 60.0;
/// How often, in times a second.
const COMPARE_HZ: f64 = 2.0;
/// How far to each side of the edge they are compared, in metres.
const NEAR_EDGE_M: f64 = 100.0;
/// The furthest apart the two servers may have one car, in metres: what
/// it drives between being shown and being compared.
const CAR_APART_MOST_M: f64 = 5.0;
/// The same for a person on foot.
const PERSON_APART_MOST_M: f64 = 1.5;
/// The largest share of the cars and people compared that may be missing
/// from the other server: those that have only just been put out or
/// taken away.
const MISSING_MOST: f64 = 0.03;

/// What the check of a shared street measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SharedReport {
    /// How many times a car near the edge was looked for on the other
    /// server.
    pub cars_compared: u32,
    /// How many times a person was.
    pub people_compared: u32,
    /// How many of all those were not there.
    pub missing: u32,
    /// The furthest a car that was there was from where the other server
    /// had it, in metres.
    pub car_apart_m: f64,
    /// How many times a car drove over the edge.
    pub crossings: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where the figures of a kind are in a server's world, in metres east
/// and north of the first server's start.
fn figures(pair: &Pair, server: usize, wanted: StandIn) -> Vec<(f64, f64)> {
    let frame = pair.servers[0].frame;
    let world = pair.servers[server].server.world();
    world
        .iter::<Appearance>()
        .filter(|(_, appearance)| {
            matches!(appearance, Appearance::Figure { kind, .. } if *kind == wanted)
        })
        .filter_map(|(entity, _)| {
            let at = frame.to_local(world.get::<ow_math::Transform>(entity)?.translation);
            Some((at.x, -at.z))
        })
        .collect()
}

/// Compares the street two servers share on the adapter `physics` makes,
/// or says what went wrong.
pub fn check_shared(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SharedReport, String> {
    let (mut pair, _) = pair_on(&Coast::with_town()?, physics, |config| {
        config.set_local_hour(12.0);
        // Both clocks stand, so that both streets are as busy.
        let _ = config.rules.set("time.fixed_hour", 12.0);
        let _ = config.rules.set("traffic.density", 4.0);
    })?;
    pair.servers[0].sit_as("Cy", 78);
    pair.servers[1].sit_as("Ben", 79);
    pair.run(SETTLE_SECONDS);

    let mut report = SharedReport {
        cars_compared: 0,
        people_compared: 0,
        missing: 0,
        car_apart_m: 0.0,
        crossings: 0,
        frames: 0,
    };
    let every = (RATE_HZ / COMPARE_HZ) as u32;
    let mut before: Vec<(f64, f64)> = Vec::new();
    for frame in 0..(COMPARE_SECONDS * RATE_HZ) as u32 {
        pair.step();
        report.frames = frame + 1;
        // A car a stride from where one was a frame ago, on the other
        // side of the edge, has driven over it.
        let cars = figures(&pair, 0, StandIn::Car);
        for now in &cars {
            let crossed = before.iter().any(|was| {
                (was.0 - now.0).hypot(was.1 - now.1) < 3.0
                    && (was.0 < EDGE_EAST_M) != (now.0 < EDGE_EAST_M)
            });
            report.crossings += u32::from(crossed);
        }
        before = cars;
        if !frame.is_multiple_of(every) {
            continue;
        }
        for (kind, most_m) in [
            (StandIn::Car, CAR_APART_MOST_M),
            (StandIn::Person, PERSON_APART_MOST_M),
        ] {
            let sides = [figures(&pair, 0, kind), figures(&pair, 1, kind)];
            for (own, other) in [(0, 1), (1, 0)] {
                for at in &sides[own] {
                    if (at.0 - EDGE_EAST_M).abs() > NEAR_EDGE_M {
                        continue;
                    }
                    let apart = sides[other]
                        .iter()
                        .map(|there| (there.0 - at.0).hypot(there.1 - at.1))
                        .fold(f64::INFINITY, f64::min);
                    if kind == StandIn::Car {
                        report.cars_compared += 1;
                    } else {
                        report.people_compared += 1;
                    }
                    if apart > most_m {
                        report.missing += 1;
                    } else if kind == StandIn::Car {
                        report.car_apart_m = report.car_apart_m.max(apart);
                    }
                }
            }
        }
    }
    let compared = report.cars_compared + report.people_compared;
    expect(report.cars_compared > 100, || {
        format!("too few cars near the edge to compare: {report:?}")
    })?;
    expect(report.people_compared > 100, || {
        format!("too few people near the edge to compare: {report:?}")
    })?;
    expect(
        f64::from(report.missing) <= f64::from(compared) * MISSING_MOST,
        || format!("the two servers do not have the same street: {report:?}"),
    )?;
    expect(report.crossings >= 1, || {
        format!("no car drove over the edge: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_servers_share_one_street() {
        let report = check_shared(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.crossings >= 1, "{report:?}");
    }
}
