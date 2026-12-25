//! The headless check of motorcycles and bicycles in traffic.
//!
//! The made-up street is filled with both. People on bicycles must keep to
//! the edge of the road and go at a bicycle's speed. The player then runs into
//! one: its rider must fall off, lie apart from what they rode, get up, walk
//! back and ride on, and the player must be told what they did and pay for it.

use super::collide::{run_into_traffic, traffic};
use super::{Coast, STREET_NORTH_M, Session, expect};
use crate::play::ConflictWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;

/// How long the riders are watched before the player drives, in seconds.
const WATCHED_S: f64 = 12.0;
/// The slowest anything counts as on its way, and the fastest a bicycle may
/// go, in metres per second.
const UNDER_WAY_M_S: f64 = 3.0;
const BICYCLE_MOST_M_S: f64 = 7.0;
/// What seems faster than this has only just come out.
const NEW_FROM_M_S: f64 = 30.0;
/// How far from the middle of the road a bicycle under way keeps at least, in
/// metres.
const FROM_MIDDLE_LEAST_M: f64 = 2.5;
/// How far along the street from the start riders are watched, in metres: away
/// from its ends.
const WATCHED_WITHIN_M: f64 = 90.0;
/// How long whoever fell is given to be on their way again, in seconds.
const BACK_ON_WITHIN_S: f64 = 60.0;
/// How long a driver who has been run into stays, in seconds: shorter than as
/// shipped, to keep the check short.
const STOPPED_S: f64 = 8.0;

/// What the check of riders in traffic measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RidersReport {
    /// How many motorcycles and how many bicycles were on the street at once.
    pub most: (usize, usize),
    /// The nearest a bicycle under way came to the middle of the road, in
    /// metres.
    pub from_middle_m: f64,
    /// How fast the bicycles went, at most, in metres per second.
    pub bicycle_m_s: f64,
    /// How fast the player ran into one, in metres per second.
    pub closing_m_s: f64,
    /// How long its rider was off it, in seconds.
    pub off_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn street(physics: Box<dyn PhysicsPort>, bicycles: f64) -> Result<Session, String> {
    Session::start(physics, Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
        let _ = config.rules.set("traffic.density", 4.0);
        let _ = config.rules.set("traffic.bicycle_share", bicycles);
        let _ = config.rules.set("traffic.motorcycle_share", 1.0 - bicycles);
        let _ = config.rules.set("traffic.stopped_after_crash_s", STOPPED_S);
        // Whatever is run into can be ridden on.
        let _ = config.rules.set("traffic.wreck_below", 0.0);
        let _ = config.rules.set("ecology.plants", 0.0);
    })
}

/// Fills a street with motorcycles and bicycles, and has a player run into one
/// of each, on the adapters `physics` makes. Reports how the riders fared, or
/// says what went wrong.
pub fn check_riders(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RidersReport, String> {
    let (from_middle_m, bicycle_m_s, bicycles, watched) = watch(physics())?;
    let motorcycle = strike(physics(), 0.0)?;
    let bicycle = strike(physics(), 1.0)?;
    Ok(RidersReport {
        most: (motorcycle.count, bicycles),
        from_middle_m,
        bicycle_m_s,
        closing_m_s: motorcycle.closing_m_s.max(bicycle.closing_m_s),
        off_s: motorcycle.off_s.max(bicycle.off_s),
        frames: watched + motorcycle.frames + bicycle.frames,
    })
}

/// Watches a street full of bicycles.
fn watch(physics: Box<dyn PhysicsPort>) -> Result<(f64, f64, usize, u32), String> {
    let mut session = street(physics, 1.0)?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (mut from_middle_m, mut fastest_m_s, mut most) = (f64::INFINITY, 0.0_f64, 0);
    let mut before = Vec::new();
    for _ in 0..(WATCHED_S * super::RATE_HZ) as u32 {
        session.step()?;
        most = most.max(traffic(&session).bicycles);
        let places = session.traffic();
        for (east_m, north_m) in &places {
            // Where the same one was a frame ago is the nearest place there
            // was.
            let went_m = before
                .iter()
                .map(|(east, north): &(f64, f64)| (east - east_m).hypot(north - north_m))
                .fold(f64::INFINITY, f64::min);
            let speed_m_s = went_m * super::RATE_HZ;
            if !(UNDER_WAY_M_S..NEW_FROM_M_S).contains(&speed_m_s)
                || east_m.abs() > WATCHED_WITHIN_M
            {
                continue;
            }
            fastest_m_s = fastest_m_s.max(speed_m_s);
            from_middle_m = from_middle_m.min((north_m - STREET_NORTH_M).abs());
        }
        before = places;
    }
    let seen = traffic(&session);
    expect(most >= 2 && seen.bicycles == seen.cars, || {
        format!("a street of bicycles has other things on it: {seen:?}")
    })?;
    expect(
        (UNDER_WAY_M_S..BICYCLE_MOST_M_S).contains(&fastest_m_s),
        || format!("people on bicycles went at {fastest_m_s:.1} m/s"),
    )?;
    expect(from_middle_m >= FROM_MIDDLE_LEAST_M, || {
        format!("a bicycle went {from_middle_m:.1} m from the middle of the road")
    })?;
    Ok((from_middle_m, fastest_m_s, most, session.frames))
}

struct Struck {
    count: usize,
    closing_m_s: f64,
    off_s: f64,
    frames: u32,
}

/// Runs into someone on a bicycle, or on a motorcycle where `bicycles` is 0.
fn strike(physics: Box<dyn PhysicsPort>, bicycles: f64) -> Result<Struck, String> {
    let mut session = street(physics, bicycles)?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let money = session.status().money_cents;
    run_into_traffic(&mut session)?;
    let hit = traffic(&session);
    session.run("the fall", 0.5)?;
    let told = session.status().prompt;
    expect(told.contains("fell off") && told.contains("Fine"), || {
        format!("the driver was told {told:?} after a crash at {hit:?}")
    })?;
    let paid = money - session.status().money_cents;
    let fined = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<ConflictWatch>())
        .map_or(0, |watch| watch.fines_cents);
    expect(paid > 0, || {
        format!("the driver paid {paid} cents of a fine of {fined}")
    })?;
    let down = traffic(&session);
    expect(down.riders_thrown >= 1 && down.riders_off >= 1, || {
        format!("nobody fell off: {down:?}")
    })?;
    // Out of the way, so that they can ride on.
    session.set(|input| {
        input.jump = false;
        input.forward = -1.0;
    });
    session.run("backing away", 3.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    let mut off_s = 3.5;
    while traffic(&session).riders_off > 0 && off_s < BACK_ON_WITHIN_S {
        session.step()?;
        off_s += 1.0 / super::RATE_HZ;
    }
    let after = traffic(&session);
    expect(after.riders_off == 0 && after.wrecks == 0, || {
        format!("whoever fell off never got on again: {after:?}")
    })?;
    Ok(Struck {
        count: hit.motorcycles,
        closing_m_s: hit.last_closing_m_s,
        off_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn riders_keep_to_the_edge_fall_off_and_ride_on() {
        let report = check_riders(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.most.0 >= 1, "{report:?}");
    }
}
