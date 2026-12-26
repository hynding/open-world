//! The headless check of the horses at the stables.
//!
//! Two horses wait side by side in a made-up yard. The player mounts one, turns it where
//! it stands, and has it walk, trot and gallop. It stops by itself when it is no longer
//! asked to go on, and gets its rider off where they want to.

use super::strike::resource;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use crate::play::{HorseWatch, Stable};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_vehicles::HorseRules;

/// Where the yard is: metres east and north of the start.
const YARD_AT_M: (f64, f64) = (20.0, 20.0);
/// How many horses wait there.
const HORSES: u32 = 2;

/// What the check of the horses measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HorseReport {
    /// How fast it walked, trotted and galloped, in metres per second.
    pub paces_m_s: [f64; 3],
    /// How long it took to stop from a gallop, in seconds.
    pub stops_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Rides a horse on what `physics` makes and reports how it went, or says what went
/// wrong.
pub fn check_horse(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HorseReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let coast = Coast::new()?;
    let yard = coast.place(YARD_AT_M.0, YARD_AT_M.1);
    let mut session = Session::start(physics(), coast, |config| {
        config.stables = vec![Stable {
            name: "The yard".to_owned(),
            place: yard,
            heading_rad: 0.0,
            horses: HORSES,
        }];
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the horses being put out", 1.5)?;
    let watch: HorseWatch = resource(&session);
    expect(watch.places.len() == HORSES as usize, || {
        format!("not every horse waits in the yard: {watch:?}")
    })?;
    let nearest = session
        .around(&watch.places)
        .into_iter()
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
        .ok_or("no horse waits in the yard".to_owned())?;
    walk_to(&mut session, "walking to a horse", nearest, 1.2, 60.0)?;
    session.run("standing by it", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("mount the horse"), || {
        format!("the horse is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let mounted = session.until("getting on", 3.0, |m| m.activity == Riding)?;
    drawn_as(&mounted, StandIn::Horse)?;

    // Round to the east without a step, and off.
    let rules = HorseRules::default();
    session.set(|input| input.right = 1.0);
    let turns_s = std::f64::consts::FRAC_PI_2 / rules.turns_rad_s;
    let turned = session.run("turning where it stands", turns_s)?;
    expect(turned.speed_m_s < 0.1, || {
        format!("it did not turn where it stood: {turned:?}")
    })?;
    let mut paces_m_s = [0.0; 3];
    let asked = [
        ("walking", true, false, rules.walk_m_s),
        ("trotting", false, false, rules.trot_m_s),
        ("galloping", false, true, rules.gallop_m_s),
    ];
    for ((name, crouch, sprint, wanted_m_s), pace_m_s) in asked.into_iter().zip(&mut paces_m_s) {
        session.set(|input| {
            (input.right, input.forward) = (0.0, 1.0);
            (input.crouch, input.sprint) = (crouch, sprint);
        });
        let goes = session.run(name, 6.0)?;
        *pace_m_s = goes.speed_m_s;
        expect((goes.speed_m_s - wanted_m_s).abs() < 0.3, || {
            format!("{name}, it does not go {wanted_m_s} m/s: {goes:?}")
        })?;
        let goes_east = goes
            .course_rad
            .is_some_and(|course| (course - std::f64::consts::FRAC_PI_2).abs() < 0.15);
        expect(goes_east && goes.clearance_m.abs() < 0.3, || {
            format!("{name}, it does not go where it was turned: {goes:?}")
        })?;
    }
    session.set(|input| {
        (input.forward, input.sprint) = (0.0, false);
    });
    let before = session.frames;
    session.until("it stopping by itself", 20.0, |m| m.speed_m_s < 0.05)?;
    let stops_s = f64::from(session.frames - before) / super::RATE_HZ;
    session.set(|input| input.use_presses += 1);
    session.until("getting off", 3.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 1.0)?;
    let watch: HorseWatch = resource(&session);
    expect(
        watch.mounted == 1 && watch.places.len() == HORSES as usize,
        || format!("the horses were counted wrongly: {watch:?}"),
    )?;
    Ok(HorseReport {
        paces_m_s,
        stops_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_horse_walks_trots_gallops_and_stops() {
        let report = check_horse(|| Box::new(NullPhysics::new())).unwrap();
        assert!((5.0..15.0).contains(&report.stops_s), "{report:?}");
    }
}
