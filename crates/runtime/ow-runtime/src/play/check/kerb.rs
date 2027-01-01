//! The headless check that cars parked at the kerb can be run into and taken.
//!
//! On the made-up coast the player drives their own car into one parked
//! across the street, gets out, walks to another and drives off in it. The
//! first must be shoved, both must draw the law's attention, and the cars
//! left behind must be taken away once the player is far off.

use super::{Coast, STREET_NORTH_M, Session, expect};
use crate::play::KerbWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::f64::consts::{FRAC_PI_2, PI};

/// How far the player drives in the car they took, in metres: past where a
/// car left behind is taken away.
const DRIVEN_OFF_M: f64 = 300.0;
/// The room in front of the car that is taken, in metres, so that it can
/// pull out.
const PULL_OUT_ROOM_M: f64 = 18.0;

/// What the check of the parked cars measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KerbReport {
    /// How many cars were parked in reach of the player at the start.
    pub parked: usize,
    /// How fast the player's car was going just before it hit one, in
    /// metres per second.
    pub hit_at_m_s: f64,
    /// How far the player went in the car they took, in metres.
    pub drove_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn watch(session: &Session) -> KerbWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<KerbWatch>())
        .cloned()
        .unwrap_or_default()
}

/// Where the parked cars are, in metres east and north of the start.
pub(super) fn parked(session: &Session, start: ow_geo::Geodetic) -> Vec<(f64, f64)> {
    let frame = ow_geo::LocalFrame::at(start);
    watch(session)
        .out
        .iter()
        .map(|(at, _)| {
            let local = frame.to_local(at.to_ecef());
            (local.x, -local.z)
        })
        .collect()
}

/// An angle as the same direction between half a turn back and half a turn
/// on, in radians.
fn turned(angle_rad: f64) -> f64 {
    (angle_rad + PI).rem_euclid(2.0 * PI) - PI
}

/// Runs into one parked car and drives off in another on the adapter
/// `physics` makes and reports what happened, or says what went wrong.
pub fn check_kerb(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<KerbReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    // An adapter in which cars pass through each other has none shoved.
    let solid = physics().capabilities().collisions;
    let coast = Coast::with_town()?;
    let start = coast.place(0.0, 0.0);
    let mut session = Session::start(physics(), coast, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
        let _ = config.rules.set("traffic.parked_share", 0.5);
        let _ = config.rules.set("time.fixed_hour", 3.5);
        let _ = config.rules.set("alarm.share", 1.0);
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the cars being put out", 3.0)?;
    let cars = parked(&session, start);
    expect(cars.len() >= 6, || {
        format!("only {} cars are parked on the street", cars.len())
    })?;
    for (east_m, north_m) in &cars {
        let aside_m = (north_m - STREET_NORTH_M).abs();
        expect((3.6..5.5).contains(&aside_m), || {
            format!("a car is parked {aside_m:.1} m from the middle of the road at {east_m:.0} m")
        })?;
    }

    // Into the player's own car, and across the street into a parked one.
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    let mut at = session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    // The nearest one on the far side.
    let target = cars
        .iter()
        .copied()
        .filter(|(_, north_m)| *north_m > STREET_NORTH_M)
        .min_by(|a, b| (a.0 - at.east_m).abs().total_cmp(&(b.0 - at.east_m).abs()))
        .ok_or("nobody is parked on the far side of the street")?;
    session.set(|input| input.forward = 0.6);
    let mut hit_at_m_s = 0.0;
    let mut heading_rad = 0.0;
    for _ in 0..(12.0 * super::RATE_HZ) as u32 {
        if watch(&session).awake > 0 {
            break;
        }
        hit_at_m_s = at.speed_m_s;
        let wanted = (target.0 - at.east_m).atan2(target.1 - at.north_m);
        heading_rad = at.course_rad.unwrap_or(heading_rad);
        let right = (turned(wanted - heading_rad) * 2.0).clamp(-1.0, 1.0) as f32;
        session.set(|input| input.right = right);
        if let Some(moment) = session.step()? {
            at = moment;
        }
    }
    session.set(|input| (input.forward, input.right) = (0.0, 0.0));
    let woken = watch(&session);
    expect(woken.awake == 1 && woken.out.len() < cars.len(), || {
        format!(
            "the car at {target:?} was not woken from {at:?}: {} awake",
            woken.awake
        )
    })?;
    session.run("the cars coming to rest", 0.5)?;
    if solid {
        let told = session.status().prompt;
        expect(watch(&session).struck == 1, || {
            format!("a parked car was hit at {hit_at_m_s:.1} m/s and not shoved: {told:?}")
        })?;
        expect(told.starts_with("You ran into a parked car."), || {
            format!("the driver was told {told:?}")
        })?;
    }
    session.set(|input| input.jump = true);
    session.until("stopping", 8.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    at = session.until("getting out", 2.0, |m| m.activity == OnFoot)?;

    // On foot to one that has room to pull out, on whichever side.
    let cars = parked(&session, start);
    let choice = cars
        .iter()
        .copied()
        .filter(|(east_m, north_m)| {
            // Those on the far side face west, the others east.
            let way = if *north_m > STREET_NORTH_M { -1.0 } else { 1.0 };
            (east_m - at.east_m).abs() > 8.0
                && !cars.iter().any(|(other, side)| {
                    (side - north_m).abs() < 2.0
                        && ((other - east_m) * way) > 0.1
                        && ((other - east_m) * way) < PULL_OUT_ROOM_M
                })
        })
        .min_by(|a, b| {
            let away = |c: &(f64, f64)| (c.0 - at.east_m).hypot(c.1 - at.north_m);
            away(a).total_cmp(&away(b))
        })
        .ok_or("no parked car has room to pull out")?;
    session.set(|input| input.forward = 1.0);
    // Along the middle of the road first, clear of the other cars.
    for _ in 0..(90.0 * super::RATE_HZ) as u32 {
        let (east_m, mut north_m) = (choice.0 - at.east_m, choice.1 - at.north_m);
        if east_m.hypot(north_m) <= 3.0 {
            break;
        }
        if east_m.abs() > 1.0 {
            north_m = STREET_NORTH_M - at.north_m;
        }
        session.set(|input| input.heading_rad = east_m.atan2(north_m) as f32);
        if let Some(moment) = session.step()? {
            at = moment;
        }
    }
    session.set(|input| input.forward = 0.0);
    at = session.run("standing by the parked car", 6.5)?;
    let offered = session.status().prompt;
    expect(offered == "Press E to take this car", || {
        format!("standing at {at:?} by the car at {choice:?} the prompt is {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    at = session.until("getting into the parked car", 1.0, |m| {
        m.activity == Driving
    })?;
    let told = session.status().prompt;
    expect(told.starts_with("This is someone's car."), || {
        format!("whoever took the car was told {told:?}")
    })?;
    let flashing = session.status().signals;
    expect(
        told.contains("Its alarm goes off.") && flashing.iter().any(|it| it.to_right),
        || format!("the car's alarm did not go off: {told:?} {flashing:?}"),
    )?;
    // Down to its wires, and it is quiet.
    session.set(|input| (input.crouch, input.use_presses) = (true, input.use_presses + 1));
    session.run("stopping the alarm", 0.3)?;
    session.set(|input| input.crouch = false);
    let status = session.status();
    // That of the car they ran into may still sound.
    let flashes = |signal: &ow_session::Signal| Some(signal.id) == status.follow;
    expect(
        !status.signals.iter().any(flashes) && status.activity == Driving,
        || format!("the alarm did not stop: {status:?}"),
    )?;
    let chirps = super::sound::said(&session, ow_sound::NoiseKind::AlarmOff);
    expect(chirps == 1, || format!("the car chirped {chirps} times"))?;
    let after = watch(&session);
    expect(after.taken == 1 && after.awake == 2, || {
        format!("{} taken and {} awake", after.taken, after.awake)
    })?;

    // Out onto the road and away along it.
    let way = if choice.1 > STREET_NORTH_M { -1.0 } else { 1.0 };
    let from = at;
    let mut heading_rad = way * FRAC_PI_2;
    session.set(|input| input.forward = 0.6);
    for _ in 0..(90.0 * super::RATE_HZ) as u32 {
        if at.distance_m(&from) >= DRIVEN_OFF_M {
            break;
        }
        // Heads for a point on the road some way ahead.
        let wanted = (way * 9.0).atan2(STREET_NORTH_M - at.north_m);
        heading_rad = at.course_rad.unwrap_or(heading_rad);
        let right = (turned(wanted - heading_rad) * 2.0).clamp(-1.0, 1.0) as f32;
        session.set(|input| input.right = right);
        if let Some(moment) = session.step()? {
            at = moment;
        }
    }
    session.run("driving on", 1.0)?;
    let left = watch(&session);
    let report = KerbReport {
        parked: cars.len(),
        hit_at_m_s,
        drove_m: at.distance_m(&from),
        frames: session.frames,
    };
    expect(report.drove_m >= DRIVEN_OFF_M, || {
        format!("the car that was taken got nowhere: {report:?}, {at:?}")
    })?;
    expect(left.awake == 1, || {
        format!(
            "{} cars from the kerb are awake with one driven: {report:?}",
            left.awake
        )
    })?;
    expect(left.out.is_empty(), || {
        format!(
            "{} parked cars are out with nobody within {:.0} m of the street",
            left.out.len(),
            report.drove_m
        )
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_parked_car_can_be_run_into_and_taken() {
        let report = check_kerb(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.hit_at_m_s > 1.0, "{report:?}");
    }
}
