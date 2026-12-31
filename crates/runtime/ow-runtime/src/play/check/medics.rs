//! The headless check of ambulances.
//!
//! Someone falls ill where roads meet. An ambulance comes from out of sight
//! with its siren on, drivers pull over, and the crew kneels beside them until
//! they get up; then it drives off. A player who gives first aid saves the crew
//! most of its work, and with the rule off nobody falls ill by themselves.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{ConflictWatch, MedicsWatch, PlayConfig, TakeIll, TrafficWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// The longest an ambulance may take, in seconds.
const COMES_WITHIN_S: f64 = 100.0;
/// The longest that what is said of a call stands where the use control is explained, in
/// seconds.
const READS_FOR_S: f64 = 8.0;

/// What the check of ambulances measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MedicsReport {
    /// How long the ambulance took to come, in seconds.
    pub took_s: f64,
    /// The most drivers that were at the side of the road for it at once.
    pub at_the_side: usize,
    /// How long the crew looked after someone without first aid and with it,
    /// in seconds.
    pub treated_s: (f64, f64),
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How many figures of a kind there are.
pub(super) fn count(session: &Session, of: StandIn) -> usize {
    session.simulation.server().map_or(0, |server| {
        server
            .world()
            .iter::<Appearance>()
            .filter(|(_, look)| matches!(look, Appearance::Figure { kind, .. } if *kind == of))
            .count()
    })
}

fn town(physics: Box<dyn PhysicsPort>) -> Result<Session, String> {
    town_with(physics, |_, _| {})
}

/// The town where roads meet, with changes of the check's own.
pub(super) fn town_with(
    physics: Box<dyn PhysicsPort>,
    adjust: impl FnOnce(&mut PlayConfig, &Coast),
) -> Result<Session, String> {
    town_on(physics, Coast::with_crossroads()?, adjust)
}

/// The same on a coast of the check's own.
pub(super) fn town_on(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    adjust: impl FnOnce(&mut PlayConfig, &Coast),
) -> Result<Session, String> {
    let mut own = PlayConfig::free_play(coast.start, 0.0);
    adjust(&mut own, &coast);
    let mut session = Session::start(physics, coast, |config| {
        config.stations = own.stations;
        config.rules.overlay(&own.rules);
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("time.fixed_hour", 17.0),
            ("traffic.density", 1.5),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the roads filling", 4.0)?;
    Ok(session)
}

/// Has someone near the player fall ill.
pub(super) fn call(session: &mut Session) -> Result<MedicsWatch, String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(TakeIll);
    session.run("someone falling ill", 1.0)?;
    let watch: MedicsWatch = resource(session);
    expect(watch.lies_at.is_some(), || {
        format!("nobody fell ill: {watch:?}")
    })?;
    Ok(watch)
}

/// Waits for the crew to have them on their feet. Returns the most drivers at
/// the side of the road at once, and how long the crew knelt, in seconds.
pub(super) fn wait_for_help(session: &mut Session) -> Result<(usize, f64), String> {
    let before: MedicsWatch = resource(session);
    let (mut most, mut hurried, mut knelt_s) = (0, 0, 0.0);
    let mut waited_s = 0.0;
    loop {
        session.run("waiting for an ambulance", 0.25)?;
        waited_s += 0.25;
        let watch: MedicsWatch = resource(session);
        let traffic: TrafficWatch = resource(session);
        most = most.max(traffic.at_the_side);
        hurried += count(session, StandIn::AmbulanceHurrying);
        if watch.kneeling > 0 {
            knelt_s += 0.25;
            expect(count(session, StandIn::AmbulanceHurrying) == 0, || {
                "the siren is still on".to_owned()
            })?;
            expect(count(session, StandIn::AmbulanceThere) > 0, || {
                "no lights flash beside them".to_owned()
            })?;
        }
        if watch.helped > before.helped {
            break;
        }
        expect(waited_s < COMES_WITHIN_S + 60.0, || {
            format!("no help after {waited_s} s: {watch:?}")
        })?;
    }
    expect(hurried > 0, || "no siren was on".to_owned())?;
    Ok((most, knelt_s))
}

/// Has two people fall ill on `physics` and reports how they fared, or says
/// what went wrong.
pub fn check_medics(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<MedicsReport, String> {
    let mut session = town(physics())?;
    let none: MedicsWatch = resource(&session);
    expect(none.taken_ill == 0, || {
        format!("somebody fell ill with no calls to come: {none:?}")
    })?;
    call(&mut session)?;
    let (at_the_side, treated_s) = wait_for_help(&mut session)?;
    let came: MedicsWatch = resource(&session);
    expect(came.last_took_s < COMES_WITHIN_S, || {
        format!("the ambulance took too long: {came:?}")
    })?;
    session.run("the crew getting back in", 15.0)?;
    let after: MedicsWatch = resource(&session);
    let people: ConflictWatch = resource(&session);
    expect(
        after.ambulance.is_none() && after.lies_at.is_none() && after.kneeling == 0,
        || format!("the call is not over: {after:?}"),
    )?;
    expect(
        count(&session, StandIn::Kneeling) == 0 && people.down == 0,
        || format!("somebody is still on the ground: {people:?}"),
    )?;
    let mut frames = session.frames;
    drop(session);

    // Again, with a player who helps before they come.
    let mut session = town(physics())?;
    let ill = call(&mut session)?;
    let at = ill.lies_at.ok_or("nobody lies there")?;
    let place = session
        .around(&[at])
        .first()
        .copied()
        .ok_or("nobody lies there")?;
    walk_to(&mut session, "walking to them", place, 1.4, 60.0)?;
    session.run("standing beside them", 0.5)?;
    // Whoever is near reads of the call first, for a few seconds.
    let mut read_s = 0.0;
    while session.status().prompt.contains("has collapsed") && read_s < READS_FOR_S {
        session.run("reading of the call", 0.25)?;
        read_s += 0.25;
    }
    let prompt = session.status().prompt;
    expect(prompt.contains("first aid"), || {
        format!("beside someone taken ill the player is told {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("giving first aid", 0.5)?;
    let aided: MedicsWatch = resource(&session);
    expect(aided.first_aid == 1, || {
        format!("no first aid was given: {aided:?}")
    })?;
    let (_, aided_s) = wait_for_help(&mut session)?;
    expect(aided_s < treated_s * 0.7, || {
        format!("first aid saved nothing: {aided_s} s against {treated_s} s")
    })?;
    frames += session.frames;
    Ok(MedicsReport {
        took_s: came.last_took_s,
        at_the_side,
        treated_s: (treated_s, aided_s),
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_ambulance_comes_to_someone_taken_ill() {
        let report = check_medics(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.at_the_side > 0, "{report:?}");
    }
}
