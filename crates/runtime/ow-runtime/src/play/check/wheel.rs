//! The headless check of the big wheel.
//!
//! A big wheel stands where the made-up house was, and the house is
//! gone. A player walks up, asks for a car, waits for it to stop at the
//! bottom, goes up over the top in it, asks to get off and is let out at
//! the foot. One who asks and walks away is not taken along, and with
//! the wheel's rules off there is nothing to ride.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, HOUSE_EAST_M, HOUSE_NORTH_M, Session, coast_height_m, expect};
use crate::PlacedWheel;
use crate::play::{PlayConfig, WheelWatch};
use ow_assembly::{BigWheel, WheelShape};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the player stands to ask for a car: metres east and north of
/// the start, clear of the step.
const ASKS_AT_M: (f64, f64) = (HOUSE_EAST_M, HOUSE_NORTH_M - 3.4);
/// How far a rider may be from the ring the cars' floors go round, in
/// metres.
const RING_SLACK_M: f64 = 0.2;

/// What the check of the big wheel measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelReport {
    /// How long the player waited for a car, in seconds.
    pub waited_s: f64,
    /// How high the player was carried over the foot of the wheel, in
    /// metres.
    pub highest_m: f64,
    /// How fast the wheel carried them, in metres per second.
    pub speed_m_s: f64,
    /// The furthest the player was from the ring that the cars' floors go
    /// round, in metres.
    pub off_ring_m: f64,
    /// How long it took to be let out once asked, in seconds.
    pub let_out_s: f64,
    /// How many frames the first session took.
    pub frames: u32,
}

pub(super) fn watch(session: &Session) -> WheelWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<WheelWatch>())
        .cloned()
        .unwrap_or_default()
}

pub(super) fn put_wheel(config: &mut PlayConfig, coast: &Coast) {
    let mut foot = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    foot.height_m = coast_height_m(HOUSE_NORTH_M);
    config.wheels = vec![PlacedWheel {
        name: "Test Wheel".to_owned(),
        foot,
        // The axle points north, so the wheel runs east and west.
        facing_rad: 0.0,
        shape: WheelShape::default(),
    }];
}

/// Walks to the foot of the wheel and asks for a car.
pub(super) fn ask(session: &mut Session) -> Result<(), String> {
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(session, "walking to the wheel", ASKS_AT_M, 0.6, 40.0)?;
    session.run("standing at the wheel", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("ride the Test Wheel"), || {
        format!("nothing is offered at the foot of the wheel: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("asking for a car", 0.1)?;
    let seen = watch(session);
    expect(seen.waiting == 1 && seen.got_on == 0, || {
        format!("whoever asked for a car is not waiting for one: {seen:?}")
    })
}

/// Rides the big wheel on the adapters `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_wheel(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WheelReport, String> {
    use PlayerActivity::{OnFoot, OnWheel};
    let shape = WheelShape::default();
    let session = |rules: &[(&str, f64)]| -> Result<Session, String> {
        let coast = Coast::new()?;
        let mut wheeled = PlayConfig::free_play(coast.start, 0.0);
        put_wheel(&mut wheeled, &coast);
        Session::start(physics(), coast, |config| {
            config.wheels = wheeled.wheels;
            for (name, value) in rules {
                let _ = config.rules.set(name, *value);
            }
        })
    };
    let mut ride = session(&[])?;
    ask(&mut ride)?;
    let asked = ride.frames;
    ride.until("waiting for a car", 40.0, |m| m.activity == OnWheel)?;
    let on = ride.run("sitting down", 0.1)?;
    drawn_as(&on, StandIn::Sitting)?;
    let seconds = |frames: u32| f64::from(frames) / super::RATE_HZ;
    let waited_s = seconds(ride.frames - asked);

    // Up and over, always where the floor of a car is.
    let foot_m = coast_height_m(HOUSE_NORTH_M);
    let middle_m = foot_m + f64::from(shape.hub_m - shape.floor_m);
    let (mut highest_m, mut speed_m_s, mut off_ring_m): (f64, f64, f64) = (0.0, 0.0, 0.0);
    let aside_m = f64::from(BigWheel::new(shape.clone()).seat_m().x);
    let mut over = false;
    ride.until("going over the top", 40.0, |m| {
        // They sit to the side of the middle of the car.
        let out_m = (m.east_m - HOUSE_EAST_M - aside_m).hypot(m.height_m - middle_m);
        off_ring_m = off_ring_m.max((out_m - f64::from(shape.radius_m)).abs());
        highest_m = highest_m.max(m.height_m - foot_m);
        speed_m_s = speed_m_s.max(m.speed_m_s);
        over = over || m.height_m - foot_m > 22.0;
        over && m.height_m < middle_m
    })?;
    expect(off_ring_m < RING_SLACK_M, || {
        format!("a rider was {off_ring_m:.2} m from where the cars go")
    })?;
    let told = ride.status();
    expect(
        told.prompt.contains("get off") && told.wheels.len() == 1 && told.wheels[0].powered,
        || format!("a rider is not told of the wheel: {told:?}"),
    )?;

    // Off at the bottom.
    ride.set(|input| input.use_presses += 1);
    let wants = ride.frames;
    let off = ride.until("being let out", 60.0, |m| m.activity != OnWheel)?;
    let let_out_s = seconds(ride.frames - wants);
    let stands = ride.run("standing at the foot again", 1.0)?;
    let away_m = (stands.east_m - HOUSE_EAST_M).hypot(stands.north_m - HOUSE_NORTH_M);
    expect(
        stands.activity == OnFoot && away_m < 6.0 && stands.clearance_m.abs() < 0.5,
        || format!("getting off the wheel left the player at {stands:?}, after {off:?}"),
    )?;
    let seen = watch(&ride);
    expect(
        seen.got_on == 1 && seen.got_off == 1 && seen.aboard == 0 && seen.waiting == 0,
        || format!("one ride is not what the wheel says it gave: {seen:?}"),
    )?;
    expect(ride.status().health > 0.99, || "the ride hurt".to_owned())?;
    let frames = ride.frames;

    // Whoever walks off is not taken along.
    let mut fickle = session(&[("wheel.turns_per_min", 0.5)])?;
    ask(&mut fickle)?;
    walk_to(&mut fickle, "walking off", (0.0, 0.0), 1.0, 40.0)?;
    fickle.run("the car coming down for nobody", 10.0)?;
    let seen = watch(&fickle);
    expect(seen.got_on == 0 && seen.waiting == 0, || {
        format!("a player who walked off was taken along: {seen:?}")
    })?;

    // With the rules off there is no ride.
    let mut shut = session(&[("wheel.enabled", 0.0)])?;
    expect(ask(&mut shut).is_err(), || {
        "a wheel that is shut offers rides".to_owned()
    })?;

    Ok(WheelReport {
        waited_s,
        highest_m,
        speed_m_s,
        off_ring_m,
        let_out_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_rides_the_big_wheel_up_and_over_and_gets_off() {
        let report = check_wheel(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.highest_m > 22.0, "{report:?}");
        assert!((2.5..3.2).contains(&report.speed_m_s), "{report:?}");
    }
}
