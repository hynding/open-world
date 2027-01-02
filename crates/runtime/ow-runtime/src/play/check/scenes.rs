//! The headless check of the tape that ambulance and police crews put up.
//!
//! Somebody is taken ill by a street. The crew of the ambulance puts tape round them, and it
//! is gone once they are on their feet. Then the police hear that a road has fallen in: a car
//! comes, two officers stand before a wider ring of tape, no traffic drives through it, and
//! after a while they take it down and leave. The same place is not closed again at once, and
//! with the rules off nobody comes and no tape goes up.

use super::medics::{call, count, town_with};
use super::strike::resource;
use super::{Session, expect};
use crate::play::{CordonWatch, MedicsWatch, ReportScene, SceneKind, SceneWatch};
use ow_destruction::SceneRules;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::Transform;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, StandIn};

/// Where the road falls in, in metres east and north of the start, and how far that reaches.
const ROAD_AT_M: (f64, f64) = (0.0, 60.0);
const REACHES_M: f64 = 3.0;
/// How long the officers stay in the check, in seconds.
const STAYS_S: f64 = 25.0;
/// The longest a crew may take to come, in seconds.
const COMES_WITHIN_S: f64 = 150.0;

/// What the check of crews' tape measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneReport {
    /// How many lengths of tape the ambulance's crew put up at the most.
    pub aid_lengths: usize,
    /// How many the police did.
    pub police_lengths: usize,
    /// How long the police took to come, in seconds.
    pub came_after_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn start(physics: Box<dyn PhysicsPort>, rules: &[(&str, f64)]) -> Result<Session, String> {
    town_with(physics, |config, _| {
        for (rule, value) in [
            // Those who fall ill lie on the pavement.
            ("cordon.aid_from_lane_m", 15.0),
            ("scene.stays_s", STAYS_S),
            ("car_fire.a_day", 0.0),
            ("breakdown.enabled", 0.0),
        ]
        .iter()
        .chain(rules)
        {
            let _ = config.rules.set(rule, *value);
        }
    })
}

fn report(session: &mut Session, place: Geodetic) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(ReportScene {
        place,
        reaches_m: REACHES_M,
        kind: SceneKind::Sinkhole,
    });
    Ok(())
}

/// How far cars that are no crew's are from a place, the nearest, in metres.
fn nearest_car_m(session: &Session, place: Geodetic) -> f64 {
    let frame = LocalFrame::at(place);
    let Some(server) = session.simulation.server() else {
        return f64::INFINITY;
    };
    let world = server.world();
    let cars = world.iter::<Appearance>().filter(|(_, look)| {
        matches!(
            look,
            Appearance::Figure {
                kind: StandIn::Car,
                ..
            }
        )
    });
    let places = cars.filter_map(|(entity, _): (Entity, _)| world.get::<Transform>(entity));
    places
        .map(|at| frame.to_local(at.translation))
        .map(|at| at.x.hypot(at.z))
        .fold(f64::INFINITY, f64::min)
}

/// Has crews close places off on `physics` and reports how, or says what went wrong.
pub fn check_scenes(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SceneReport, String> {
    let mut session = start(physics(), &[])?;
    call(&mut session)?;
    let mut aid_lengths = 0;
    let mut waited_s = 0.0;
    while resource::<MedicsWatch>(&session).helped == 0 {
        session.run("an ambulance at work", 0.25)?;
        waited_s += 0.25;
        aid_lengths = aid_lengths.max(resource::<CordonWatch>(&session).lengths);
        expect(waited_s < COMES_WITHIN_S + 60.0, || {
            format!("no help after {waited_s} s")
        })?;
    }
    expect(aid_lengths >= 4, || {
        format!("the ambulance's crew put up {aid_lengths} lengths of tape")
    })?;
    session.run("them getting up", 0.5)?;
    expect(count(&session, StandIn::Tape) == 0, || {
        "tape hangs round somebody who is on their feet".to_owned()
    })?;

    let place = session.coast.place(ROAD_AT_M.0, ROAD_AT_M.1);
    report(&mut session, place)?;
    let mut came_after_s = 0.0;
    while resource::<SceneWatch>(&session).arrived == 0 {
        session.run("the police coming", 0.25)?;
        came_after_s += 0.25;
        expect(came_after_s < COMES_WITHIN_S, || {
            format!("no police: {:?}", resource::<SceneWatch>(&session))
        })?;
    }
    session.run("tape going up", 12.0)?;
    let watch: SceneWatch = resource(&session);
    let police_lengths = resource::<CordonWatch>(&session).lengths;
    expect(police_lengths >= 5 && watch.standing == 2, || {
        format!("{police_lengths} lengths of tape and {watch:?}")
    })?;
    let clear_m = SceneRules::default().radius_m(REACHES_M) - 2.0;
    let mut waited_s = 0.0;
    while resource::<SceneWatch>(&session).left == 0 {
        session.run("the street being closed", 0.25)?;
        waited_s += 0.25;
        let is_closed = resource::<CordonWatch>(&session).closed > 0;
        let near_m = nearest_car_m(&session, place);
        expect(!is_closed || near_m > clear_m, || {
            format!("a car {near_m:.1} m from the middle of a closed street")
        })?;
        expect(waited_s < STAYS_S + 60.0, || {
            "the police never leave".to_owned()
        })?;
    }
    expect(count(&session, StandIn::Tape) == 0, || {
        "the police left their tape".to_owned()
    })?;
    report(&mut session, place)?;
    session.run("hearing of it again", 1.0)?;
    expect(resource::<SceneWatch>(&session).reported == 1, || {
        "the police come to the same place again at once".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    let off = [("scene.enabled", 0.0), ("cordon.enabled", 0.0)];
    let mut session = start(physics(), &off)?;
    report(&mut session, place)?;
    call(&mut session)?;
    session.run("nobody closing anything", 20.0)?;
    expect(
        resource::<SceneWatch>(&session).reported == 0 && count(&session, StandIn::Tape) == 0,
        || "a place is closed though none should be".to_owned(),
    )?;
    frames += session.frames;
    Ok(SceneReport {
        aid_lengths,
        police_lengths,
        came_after_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn crews_close_places_off_on_the_null_engine() {
        let report = check_scenes(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.police_lengths >= 5, "{report:?}");
    }
}
