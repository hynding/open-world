//! The headless check of the bicycle.
//!
//! A bicycle is parked near the start. The player gets on, pedals up
//! the gentle hill north of the start at ease, sprints and is quicker
//! for it until their legs give out, turns round, coasts back down
//! without pedalling, brakes and gets off.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the bicycle is parked: metres east and north of the start.
const PARKED_AT_M: (f64, f64) = (-7.5, -2.0);
/// The stamina the rider is given, in seconds of sprinting, so that the
/// check sees it run out.
const STAMINA_S: f64 = 10.0;

/// What the check of the bicycle measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CycleReport {
    /// The speed up the hill at ease, in metres per second.
    pub ease_m_s: f64,
    /// The speed up the hill sprinting, in metres per second.
    pub sprint_m_s: f64,
    /// The speed up the hill with the sprint still asked for and no
    /// stamina left, in metres per second.
    pub spent_m_s: f64,
    /// The speed coasting back down, in metres per second.
    pub coast_m_s: f64,
    /// How far north of the start the ride went, in metres.
    pub furthest_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Rides the bicycle on `physics` and reports how it went, or says what
/// went wrong.
pub fn check_cycle(physics: Box<dyn PhysicsPort>) -> Result<CycleReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let mut session = Session::start(physics, Coast::new()?, |config| {
        let _ = config.rules.set("character.stamina_s", STAMINA_S);
        let _ = config.rules.set("character.second_wind_s", STAMINA_S * 0.5);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "walking to the bicycle",
        PARKED_AT_M,
        1.0,
        30.0,
    )?;
    session.run("standing by the bicycle", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("bicycle"), || {
        format!("the bicycle is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the bicycle", 3.0, |m| m.activity == Riding)?;
    session.run("getting breath back", 8.0)?;

    // Up the hill at ease.
    session.set(|input| input.forward = 1.0);
    let ease = session.run("pedalling north at ease", 20.0)?;
    drawn_as(&ease, StandIn::Bike)?;
    expect((2.5..7.0).contains(&ease.speed_m_s), || {
        format!("pedalling up a gentle hill at ease: {ease:?}")
    })?;
    expect(ease.clearance_m.abs() < 0.3, || {
        format!("the bicycle left the ground: {ease:?}")
    })?;
    let rested = session.status().stamina;
    expect(rested > 0.99, || {
        format!("pedalling at ease cost stamina: {rested}")
    })?;

    // Sprinting is quicker and costs stamina.
    session.set(|input| input.sprint = true);
    let sprint = session.run("sprinting", STAMINA_S * 0.7)?;
    let tiring = session.status().stamina;
    expect(sprint.speed_m_s > ease.speed_m_s * 1.4, || {
        format!("sprinting is no quicker: {ease:?} then {sprint:?}")
    })?;
    expect((0.2..0.4).contains(&tiring), || {
        format!("sprinting for most of the rider's stamina left {tiring}")
    })?;
    // The legs give out and the bicycle slows, though the sprint is
    // still asked for.
    session.run("sprinting to the end", STAMINA_S * 0.3 + 0.5)?;
    let spent = session.run("slowing", 8.0)?;
    expect(spent.speed_m_s < sprint.speed_m_s * 0.92, || {
        format!("a rider with no stamina kept sprinting: {sprint:?} then {spent:?}")
    })?;

    // Round, and back down without pedalling.
    session.set(|input| {
        input.sprint = false;
        input.right = 1.0;
    });
    session.until("turning round", 20.0, |m| {
        m.course_rad
            .is_some_and(|course| course.cos() < -0.98 && m.speed_m_s > 0.5)
    })?;
    session.set(|input| {
        input.right = 0.0;
        input.forward = 0.0;
    });
    let turned = session.run("straightening", 0.5)?;
    let coast = session.run("coasting down", 25.0)?;
    expect(
        coast.activity == Riding && coast.north_m < turned.north_m - 60.0,
        || format!("the bicycle did not coast down the hill: {turned:?} then {coast:?}"),
    )?;
    expect(coast.speed_m_s > ease.speed_m_s, || {
        format!("coasting down is slower than pedalling up: {coast:?}")
    })?;

    // Brakes, and off.
    session.set(|input| input.jump = true);
    session.until("braking to a stop", 15.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    let off = session.until("getting off", 3.0, |m| m.activity == OnFoot)?;
    expect(off.health > 0.99, || {
        format!("getting off the bicycle hurt: {off:?}")
    })?;

    Ok(CycleReport {
        ease_m_s: ease.speed_m_s,
        sprint_m_s: sprint.speed_m_s,
        spent_m_s: spent.speed_m_s,
        coast_m_s: coast.speed_m_s,
        furthest_m: turned.north_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_rider_pedals_sprints_tires_coasts_and_gets_off() {
        let report = check_cycle(Box::new(NullPhysics::new())).unwrap();
        assert!(report.sprint_m_s > report.ease_m_s, "{report:?}");
        assert!(report.furthest_m > 100.0, "{report:?}");
    }
}
