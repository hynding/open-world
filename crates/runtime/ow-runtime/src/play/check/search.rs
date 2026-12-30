//! The headless check of how the police look for somebody.
//!
//! A car taken from the kerb with nobody about brings no police, and the same with somebody
//! to see it does. A player who stands behind a house is out of the sight of an officer who
//! comes along the street, who has to go round the house to stop them. A player wanted for
//! much is looked for by three officers and a helicopter, and is let go at the police
//! station.

use super::kerb::parked;
use super::strike::resource;
use super::traversal::walk_to;
use super::{
    Coast, HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_NORTH_M, STREET_NORTH_M, Session, expect,
};
use crate::play::{LawWatch, Refuge, Seek};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, Police};

/// How long officers are given to come, in seconds.
const COMES_WITHIN_S: f64 = 150.0;
/// How often it is looked how things stand, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;
/// Where the made-up police station is, in metres east and north of the start.
const STATION_AT_M: (f64, f64) = (-90.0, 60.0);

/// What the check of the search measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchReport {
    /// How long the player behind the house was out of the officer's sight, in seconds.
    pub hidden_s: f64,
    /// How long it took the officer to stop them, in seconds.
    pub found_s: f64,
    /// The most officers who were after one player at once.
    pub most_officers: usize,
    /// How long the helicopter was over the player, in seconds.
    pub overhead_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts in the made-up town with nobody in its traffic.
fn town(physics: Box<dyn PhysicsPort>, rules: &[(&str, f64)]) -> Result<Session, String> {
    let coast = Coast::with_town()?;
    let station = Refuge {
        name: "the made-up police station".to_owned(),
        place: coast.place(STATION_AT_M.0, STATION_AT_M.1),
        heading_rad: 0.0,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.police_stations = vec![station];
        let usual = [
            ("traffic.density", 0.0),
            ("emergency.calls_an_hour", 0.0),
            ("ecology.plants", 0.0),
            ("law.cars", 0.0),
        ];
        for (rule, value) in usual.iter().chain(rules) {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town waking", 3.0)?;
    Ok(session)
}

/// Has the player take a parked car. Returns what they were told.
fn takes_a_car(session: &mut Session) -> Result<String, String> {
    let start = session.coast.start;
    let car = parked(session, start)
        .into_iter()
        .filter(|(_, north_m)| *north_m < STREET_NORTH_M)
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
        .ok_or("nobody is parked on the street")?;
    walk_to(session, "walking to a parked car", car, 2.6, 40.0)?;
    session.run("standing beside it", 6.5)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 2.0, |m| m.activity == PlayerActivity::Driving)?;
    session.run("being told", 0.3)?;
    Ok(session.status().prompt)
}

/// Has the law look for the player as if they had done harm.
fn seek(session: &mut Session) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(Seek);
    session.run("the law taking notice", 0.5)?;
    Ok(())
}

/// Has a player do something unseen, hide, and be wanted for much on `physics`, and reports
/// how the police went about it, or says what went wrong.
pub fn check_search(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SearchReport, String> {
    let mut frames = 0;
    // Nobody near enough to see, and then no need of anybody.
    for (rule, value, is_seen) in [("law.witness_m", 0.0, false), ("law.witnesses", 0.0, true)] {
        let mut session = town(physics(), &[(rule, value), ("traffic.parked_share", 0.5)])?;
        let told = takes_a_car(&mut session)?;
        let watch: LawWatch = resource(&session);
        let as_seen = watch.warnings + watch.searches >= 1 && told.contains("police");
        let as_unseen = watch.unseen == 1
            && watch.warnings + watch.searches == 0
            && told.contains("Nobody saw it")
            && session.status().police == Police::Calm;
        expect(if is_seen { as_seen } else { as_unseen }, || {
            format!("a car was taken with {rule} at {value}: {told:?}, {watch:?}")
        })?;
        frames += session.frames;
    }

    // Behind the house, looked for from the street.
    // From near by, or the officer sees past the corner of the house.
    let near = [("traffic.parked_share", 0.0), ("law.officer_from_m", 40.0)];
    let mut session = town(physics(), &near)?;
    let east_m = HOUSE_EAST_M + 12.0;
    let behind_m = HOUSE_NORTH_M + HOUSE_HALF_DEPTH_M + 1.5;
    walk_to(&mut session, "going round", (east_m, behind_m), 1.5, 40.0)?;
    let behind = (HOUSE_EAST_M, behind_m);
    walk_to(&mut session, "going behind the house", behind, 1.0, 30.0)?;
    seek(&mut session)?;
    let (mut hidden_s, mut found_s) = (0.0, 0.0);
    while resource::<LawWatch>(&session).stopped == 0 {
        session.run("the officer looking", LOOKS_EVERY_S)?;
        found_s += LOOKS_EVERY_S;
        let is_hidden = matches!(
            session.status().police,
            Police::Sought { is_seen: false, .. }
        );
        hidden_s += if is_hidden { LOOKS_EVERY_S } else { 0.0 };
        let watch: LawWatch = resource(&session);
        expect(found_s < COMES_WITHIN_S && watch.lost == 0, || {
            format!("nobody found the player behind the house in {found_s} s: {watch:?}")
        })?;
    }
    frames += session.frames;
    drop(session);

    // Wanted for much.
    let rules = [("traffic.parked_share", 0.0), ("law.reach_m", 0.3)];
    let mut session = town(physics(), &rules)?;
    for _ in 0..3 {
        seek(&mut session)?;
    }
    let status = session.status();
    expect(
        matches!(status.police, Police::Sought { wanted: 3, .. }),
        || format!("the player is shown {:?}", status.police),
    )?;
    let (mut most_officers, mut overhead_s, mut waited_s) = (0, 0.0, 0.0);
    loop {
        // About, so that it takes them all a while.
        session.set(|input| {
            input.forward = 1.0;
            input.sprint = true;
            input.heading_rad = (waited_s * 0.35) as f32;
        });
        session.run("running from the police", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        let watch: LawWatch = resource(&session);
        most_officers = most_officers.max(watch.officers.len());
        let near = session.around(&watch.helicopters);
        let here = session.run("looking up", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        if near
            .iter()
            .any(|at| (at.0 - here.east_m).hypot(at.1 - here.north_m) < 110.0)
        {
            overhead_s += LOOKS_EVERY_S * 2.0;
        }
        if overhead_s > 10.0 && most_officers >= 3 {
            break;
        }
        expect(waited_s < COMES_WITHIN_S && watch.lost == 0, || {
            format!("{most_officers} officers and {overhead_s} s of helicopter: {watch:?}")
        })?;
        // Stopped too soon for all to come: from the start.
        if watch.stopped > 0 && matches!(session.status().police, Police::Calm) {
            return Err(format!(
                "the player was stopped after {waited_s} s with {most_officers} officers out"
            ));
        }
    }
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    let mut at = session.run("giving up", LOOKS_EVERY_S)?;
    let gave_up = at;
    while resource::<LawWatch>(&session).taken_in == 0 {
        at = session.run("being taken in", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        expect(waited_s < COMES_WITHIN_S * 1.5, || {
            let watch: LawWatch = resource(&session);
            format!("the player was not taken in after {waited_s} s: {watch:?}")
        })?;
    }
    at = session.run("standing at the station", 2.0).unwrap_or(at);
    let off_m = (at.east_m - STATION_AT_M.0).hypot(at.north_m - STATION_AT_M.1);
    expect(off_m < 6.0 && at.distance_m(&gave_up) > 20.0, || {
        format!("the player was let go {off_m:.0} m from the station: {at:?}")
    })?;
    session.run("the helicopter leaving", 45.0)?;
    let after: LawWatch = resource(&session);
    expect(
        after.helicopters.is_empty() && after.officers.is_empty() && after.helicopters_sent == 1,
        || format!("the police are still out: {after:?}"),
    )?;
    frames += session.frames;
    Ok(SearchReport {
        hidden_s,
        found_s,
        most_officers,
        overhead_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn the_police_look_where_they_saw_somebody_and_more_of_them_come() {
        let report = check_search(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
        assert_eq!(report.most_officers, 3, "{report:?}");
    }
}
